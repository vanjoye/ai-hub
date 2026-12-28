use crate::db::Database;
use crate::logger::write_app_log;
use crate::models::{AccountDto, AccountRuntimeDto, LaunchActionResultDto};
use crate::network::build_browser_proxy_flag;
use crate::validation::{validate_browser_executable, validate_http_url, validate_profile_uuid};
use crate::win32::{
    activate_browser_window_for_pids, find_browser_windows_for_pids, graceful_close_pid_windows,
    tile_windows_by_pids,
};
use std::collections::HashMap;
use std::fs::{self, OpenOptions};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

const CREATE_NO_WINDOW: u32 = 0x08000000;
const ERROR_SHARING_VIOLATION: i32 = 32;

pub struct ProcessTracker {
    /// Cached mapping of `profile_uuid -> main browser PID`.
    /// Never treated as the sole source of truth: always cross-checked against lockfile & WMI command line!
    pub pids_by_profile: Mutex<HashMap<String, u32>>,
}

impl ProcessTracker {
    pub fn new() -> Self {
        Self {
            pids_by_profile: Mutex::new(HashMap::new()),
        }
    }
}

pub fn auto_detect_edge() -> Option<PathBuf> {
    let mut candidates = vec![
        PathBuf::from(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"),
        PathBuf::from(r"C:\Program Files\Microsoft\Edge\Application\msedge.exe"),
    ];
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(local_app).join(r"Microsoft\Edge\Application\msedge.exe"));
    }
    candidates.into_iter().find(|p| p.exists() && p.is_file())
}

pub fn auto_detect_chrome() -> Option<PathBuf> {
    let mut candidates = vec![
        PathBuf::from(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
        PathBuf::from(r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe"),
    ];
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        candidates.push(PathBuf::from(local_app).join(r"Google\Chrome\Application\chrome.exe"));
    }
    candidates.into_iter().find(|p| p.exists() && p.is_file())
}

pub fn resolve_effective_browser_exe(
    browser_choice: &str,
    settings: &HashMap<String, String>,
) -> Result<PathBuf, String> {
    let custom_edge = settings
        .get("custom_edge_path")
        .map(|s| s.trim())
        .filter(|s| !s.is_empty());
    let custom_chrome = settings
        .get("custom_chrome_path")
        .map(|s| s.trim())
        .filter(|s| !s.is_empty());

    if browser_choice == "chrome" {
        if let Some(c_path) = custom_chrome {
            return validate_browser_executable(c_path);
        }
        if let Some(auto_c) = auto_detect_chrome() {
            return Ok(auto_c);
        }
        if let Some(e_path) = custom_edge {
            return validate_browser_executable(e_path);
        }
        auto_detect_edge()
            .ok_or_else(|| "未检测到本机 Chrome 或 Edge 浏览器，请在「设置」中手动指定浏览器路径".to_string())
    } else {
        if let Some(e_path) = custom_edge {
            return validate_browser_executable(e_path);
        }
        if let Some(auto_e) = auto_detect_edge() {
            return Ok(auto_e);
        }
        if let Some(c_path) = custom_chrome {
            return validate_browser_executable(c_path);
        }
        auto_detect_chrome()
            .ok_or_else(|| "未检测到本机 Edge 或 Chrome 浏览器，请在「设置」中手动指定浏览器路径".to_string())
    }
}

pub fn profile_dir_for_uuid(data_root: &Path, profile_uuid: &str) -> Result<PathBuf, String> {
    let valid = validate_profile_uuid(profile_uuid)?;
    Ok(data_root.join("profiles").join(valid))
}

/// Fast (0.01ms), zero-polling check: Chromium holds an exclusive write lock on `<user-data-dir>\lockfile`
/// for the exact lifetime of any running browser session using that directory on Windows.
pub fn is_profile_locked_running(profile_dir: &Path) -> bool {
    let lockfile = profile_dir.join("lockfile");
    if !lockfile.exists() {
        return false;
    }
    match OpenOptions::new().write(true).open(&lockfile) {
        Ok(_) => false,
        Err(e) => e.raw_os_error() == Some(ERROR_SHARING_VIOLATION),
    }
}

pub fn get_accounts_runtime_snapshot(
    data_root: &Path,
    accounts: &[AccountDto],
) -> Vec<AccountRuntimeDto> {
    accounts
        .iter()
        .map(|acc| {
            let dir = data_root.join("profiles").join(&acc.profile_uuid);
            let initialized = dir.join("Local State").exists() || dir.join("Default").exists();
            let is_running = is_profile_locked_running(&dir);
            AccountRuntimeDto {
                id: acc.id.clone(),
                is_running,
                profile_dir: dir.to_string_lossy().into_owned(),
                profile_initialized: initialized,
            }
        })
        .collect()
}

/// Re-identify main Chromium root PIDs for running isolated profiles (even after AI Hub restarts).
/// Strictly filters for `--user-data-dir` matching `profiles\<profile_uuid>` and excludes `--type=` child processes,
/// guaranteeing we NEVER target the user's daily browser windows!
pub fn resolve_main_pids_for_profiles(
    data_root: &Path,
    profile_uuids: &[String],
    tracker: &ProcessTracker,
) -> Vec<(String, u32)> {
    let mut found: HashMap<String, u32> = HashMap::new();
    let mut need_wmi_scan: Vec<String> = Vec::new();

    {
        let mut cache = tracker.pids_by_profile.lock().unwrap();
        for p_uuid in profile_uuids {
            let dir = data_root.join("profiles").join(p_uuid);
            if !is_profile_locked_running(&dir) {
                cache.remove(p_uuid);
                continue;
            }
            if let Some(&cached_pid) = cache.get(p_uuid) {
                if !find_browser_windows_for_pids(&[cached_pid]).is_empty() {
                    found.insert(p_uuid.clone(), cached_pid);
                    continue;
                }
            }
            need_wmi_scan.push(p_uuid.clone());
        }
    }

    if !need_wmi_scan.is_empty() {
        let ps_query = "Get-CimInstance Win32_Process -Filter \"Name='msedge.exe' OR Name='chrome.exe'\" | Where-Object { $_.CommandLine -like '*--user-data-dir=*' -and $_.CommandLine -notlike '*--type=*' } | Select-Object ProcessId, CommandLine | ConvertTo-Json -Compress";
        if let Ok(out) = Command::new("powershell")
            .args(["-NoProfile", "-Command", ps_query])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            if let Ok(val) = serde_json::from_str::<serde_json::Value>(text.trim()) {
                let rows = match val {
                    serde_json::Value::Array(arr) => arr,
                    obj @ serde_json::Value::Object(_) => vec![obj],
                    _ => vec![],
                };
                let mut cache = tracker.pids_by_profile.lock().unwrap();
                for p_uuid in &need_wmi_scan {
                    let needle = format!("profiles\\{}", p_uuid).to_ascii_lowercase();
                    for row in &rows {
                        let cmd = row
                            .get("CommandLine")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_ascii_lowercase();
                        if cmd.contains(&needle) {
                            if let Some(pid_u64) = row.get("ProcessId").and_then(|v| v.as_u64()) {
                                let pid = pid_u64 as u32;
                                found.insert(p_uuid.clone(), pid);
                                cache.insert(p_uuid.clone(), pid);
                                break;
                            }
                        }
                    }
                }
            }
        }
    }

    profile_uuids
        .iter()
        .filter_map(|u| found.get(u).map(|&pid| (u.clone(), pid)))
        .collect()
}

/// Switch to an already-open window for `acc` if running (unless `force_new_window` is true),
/// or launch a fresh isolated browser session using a safe independent argument array.
pub fn open_or_activate_account(
    db: &Database,
    acc: &AccountDto,
    tracker: &ProcessTracker,
    force_new_window: bool,
    override_mode: Option<&str>, // Some("standard") or Some("app")
) -> Result<LaunchActionResultDto, String> {
    open_or_activate_account_with_browser(db, acc, tracker, force_new_window, override_mode, None)
}

pub fn open_or_activate_account_with_browser(
    db: &Database,
    acc: &AccountDto,
    tracker: &ProcessTracker,
    force_new_window: bool,
    override_mode: Option<&str>,    // Some("standard") or Some("app")
    override_browser: Option<&str>, // Some("edge") or Some("chrome")
) -> Result<LaunchActionResultDto, String> {
    let profile_dir = profile_dir_for_uuid(&db.data_root, &acc.profile_uuid)?;
    fs::create_dir_all(&profile_dir)
        .map_err(|e| format!("创建账号隔离目录失败: {}", e))?;

    // 1. If already running and not forcing a new window, activate existing window first! (Section 7)
    if !force_new_window && is_profile_locked_running(&profile_dir) {
        let pairs = resolve_main_pids_for_profiles(
            &db.data_root,
            std::slice::from_ref(&acc.profile_uuid),
            tracker,
        );
        let pids: Vec<u32> = pairs.into_iter().map(|(_, p)| p).collect();
        if activate_browser_window_for_pids(&pids) {
            let ts = db.record_launch_event(acc, "切换至已打开窗口")?;
            write_app_log(
                &db.data_root,
                "INFO",
                &format!("Activated existing browser window for account_id={}", acc.id),
            );
            return Ok(LaunchActionResultDto {
                action: "activated_existing".to_string(),
                launched_at: ts,
                message: format!("已切换至「{}」正在运行的浏览器窗口", acc.nickname),
            });
        }
    }

    // 2. Validate URL & resolve genuine Edge/Chrome path
    let target_url = validate_http_url(&acc.effective_url, false)?;
    let settings = db.get_settings_map()?;
    let chosen_browser = override_browser.unwrap_or(&acc.browser);
    let exe_path = resolve_effective_browser_exe(chosen_browser, &settings)?;

    // 3. Construct independent argument array (NEVER shell-concatenated, zero unsafe security flags)
    let mut args: Vec<String> = vec![
        format!("--user-data-dir={}", profile_dir.to_string_lossy()),
        "--no-first-run".to_string(),
        "--no-default-browser-check".to_string(),
        "--new-window".to_string(),
    ];

    match acc.network_mode.as_str() {
        "direct" => {
            args.push("--no-proxy-server".to_string());
        }
        "proxy" => {
            if !acc.proxy_config_id.trim().is_empty() {
                let proxies = db.list_proxies()?;
                let px = proxies
                    .into_iter()
                    .find(|p| p.id == acc.proxy_config_id)
                    .ok_or_else(|| "该账号绑定的代理配置不存在，请先修改账号网络配置".to_string())?;
                if let Some(proxy_flag_val) = build_browser_proxy_flag(&px)? {
                    args.push(format!("--proxy-server={}", proxy_flag_val));
                } else {
                    args.push("--no-proxy-server".to_string());
                }
            }
        }
        _ => {
            // "system": inherit OS network naturally without modifying Windows global proxy
        }
    }

    let win_mode = override_mode.unwrap_or(&acc.window_mode);
    if win_mode == "app" {
        args.push(format!("--app={}", target_url));
    } else {
        args.push(target_url);
    }

    let child = Command::new(&exe_path)
        .args(&args)
        .spawn()
        .map_err(|e| format!("启动浏览器进程失败 ({}): {}", exe_path.display(), e))?;

    let spawned_pid = child.id();
    if let Ok(mut cache) = tracker.pids_by_profile.lock() {
        cache.entry(acc.profile_uuid.clone()).or_insert(spawned_pid);
    }

    let ts = db.record_launch_event(acc, "启动独立浏览器")?;
    write_app_log(
        &db.data_root,
        "INFO",
        &format!(
            "Launched isolated browser={} mode={} network={} for account_id={}",
            acc.browser, win_mode, acc.network_mode, acc.id
        ),
    );

    Ok(LaunchActionResultDto {
        action: "launched_new".to_string(),
        launched_at: ts,
        message: format!("已启动「{}」独立浏览器环境", acc.nickname),
    })
}

pub fn switch_to_running_account_window(
    db: &Database,
    acc: &AccountDto,
    tracker: &ProcessTracker,
) -> Result<bool, String> {
    let profile_dir = profile_dir_for_uuid(&db.data_root, &acc.profile_uuid)?;
    if !is_profile_locked_running(&profile_dir) {
        return Err(format!("账号「{}」当前未运行", acc.nickname));
    }
    let pairs = resolve_main_pids_for_profiles(
        &db.data_root,
        std::slice::from_ref(&acc.profile_uuid),
        tracker,
    );
    let pids: Vec<u32> = pairs.into_iter().map(|(_, p)| p).collect();
    if activate_browser_window_for_pids(&pids) {
        Ok(true)
    } else {
        Err("未能定位该账号的可见浏览器窗口，可能正在后台初始化".to_string())
    }
}

/// Safely close ONLY the browser windows belonging to `acc.profile_uuid`.
/// Never kills all `msedge.exe` / `chrome.exe` processes on the user's machine!
pub fn close_isolated_account_window(
    data_root: &Path,
    profile_uuid: &str,
    tracker: &ProcessTracker,
) -> Result<bool, String> {
    let profile_dir = profile_dir_for_uuid(data_root, profile_uuid)?;
    if !is_profile_locked_running(&profile_dir) {
        if let Ok(mut cache) = tracker.pids_by_profile.lock() {
            cache.remove(profile_uuid);
        }
        return Ok(false);
    }

    let pairs = resolve_main_pids_for_profiles(
        data_root,
        &[profile_uuid.to_string()],
        tracker,
    );

    for (_, pid) in &pairs {
        let closed = graceful_close_pid_windows(*pid);
        if closed == 0 {
            let _ = Command::new("taskkill")
                .args(["/PID", &pid.to_string(), "/T"])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        }
    }

    for _ in 0..12 {
        if !is_profile_locked_running(&profile_dir) {
            break;
        }
        thread::sleep(Duration::from_millis(200));
    }

    if is_profile_locked_running(&profile_dir) {
        for (_, pid) in &pairs {
            let _ = Command::new("taskkill")
                .args(["/PID", &pid.to_string(), "/T", "/F"])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
        }
        thread::sleep(Duration::from_millis(200));
    }

    if let Ok(mut cache) = tracker.pids_by_profile.lock() {
        cache.remove(profile_uuid);
    }
    write_app_log(
        data_root,
        "INFO",
        &format!("Closed isolated browser profile_uuid={}", profile_uuid),
    );
    Ok(true)
}

pub fn close_all_managed_browsers(db: &Database, tracker: &ProcessTracker) -> Result<usize, String> {
    let accounts = db.list_accounts()?;
    let mut closed = 0usize;
    for acc in accounts {
        if close_isolated_account_window(&db.data_root, &acc.profile_uuid, tracker).unwrap_or(false)
        {
            closed += 1;
        }
    }
    Ok(closed)
}

pub fn tile_selected_accounts(
    db: &Database,
    account_ids: &[String],
    layout: &str,
    tracker: &ProcessTracker,
) -> Result<usize, String> {
    let all = db.list_accounts()?;
    let uuids: Vec<String> = account_ids
        .iter()
        .filter_map(|id| all.iter().find(|a| &a.id == id).map(|a| a.profile_uuid.clone()))
        .collect();
    let pairs = resolve_main_pids_for_profiles(&db.data_root, &uuids, tracker);
    let pids: Vec<u32> = pairs.into_iter().map(|(_, p)| p).collect();
    tile_windows_by_pids(&pids, layout)
}

pub fn create_account_desktop_shortcut(acc: &AccountDto) -> Result<String, String> {
    let current_exe = std::env::current_exe()
        .map_err(|e| format!("无法获取当前程序路径: {}", e))?;
    let user_profile = std::env::var("USERPROFILE")
        .map_err(|_| "无法读取 USERPROFILE 环境变量".to_string())?;
    let desktop_dir = PathBuf::from(user_profile).join("Desktop");
    if !desktop_dir.exists() {
        return Err("未找到系统桌面目录".to_string());
    }

    let safe_name: String = acc
        .nickname
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '-',
            _ => c,
        })
        .collect();
    let lnk_path = desktop_dir.join(format!("智匣 - {} ({}).lnk", safe_name.trim(), acc.platform_name));

    let exe_str = current_exe.to_string_lossy().replace('\'', "''");
    let lnk_str = lnk_path.to_string_lossy().replace('\'', "''");
    let work_dir = current_exe
        .parent()
        .map(|p| p.to_string_lossy().replace('\'', "''"))
        .unwrap_or_default();

    let ps_script = format!(
        "$ws = New-Object -ComObject WScript.Shell; \
         $s = $ws.CreateShortcut('{}'); \
         $s.TargetPath = '{}'; \
         $s.Arguments = '--launch {}'; \
         $s.WorkingDirectory = '{}'; \
         $s.IconLocation = '{},0'; \
         $s.Description = 'AI Hub (智匣) 独立账号快捷启动'; \
         $s.Save()",
        lnk_str, exe_str, acc.id, work_dir, exe_str
    );

    let out = Command::new("powershell")
        .args(["-NoProfile", "-Command", &ps_script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("创建桌面快捷方式失败: {}", e))?;

    if !out.status.success() {
        return Err(format!(
            "创建快捷方式返回错误: {}",
            String::from_utf8_lossy(&out.stderr)
        ));
    }

    Ok(lnk_path.to_string_lossy().into_owned())
}
