use crate::db::Database;
use crate::models::{DesktopClientDto, LaunchActionResultDto};
use crate::validation::validate_local_application_exe;
use crate::win32::activate_any_window_for_pids;
use chrono::Local;
use serde::Deserialize;
use std::collections::HashMap;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Debug, Deserialize)]
struct PsShortcut {
    name: String,
    target: String,
}

#[derive(Debug, Deserialize)]
struct PsStartApp {
    name: String,
    app_id: String,
}

#[derive(Debug, Deserialize)]
struct PsAppx {
    name: String,
    family: String,
    location: String,
}

#[derive(Debug, Deserialize)]
struct PsUninstall {
    name: String,
    icon: String,
    location: String,
}

#[derive(Debug, Deserialize)]
struct PsProcess {
    pid: u32,
    name: String,
    exe: String,
}

#[derive(Debug, Deserialize, Default)]
struct SystemScanSnapshot {
    #[serde(default)]
    shortcuts: Vec<PsShortcut>,
    #[serde(default)]
    start_apps: Vec<PsStartApp>,
    #[serde(default)]
    appx: Vec<PsAppx>,
    #[serde(default)]
    uninstall: Vec<PsUninstall>,
}

fn run_system_client_scan() -> SystemScanSnapshot {
    let ps_script = r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
$ErrorActionPreference = 'SilentlyContinue'
$ws = New-Object -ComObject WScript.Shell
$shortcuts = @()
foreach ($dir in @("$env:APPDATA\Microsoft\Windows\Start Menu\Programs", "$env:ProgramData\Microsoft\Windows\Start Menu\Programs")) {
    if (Test-Path $dir) {
        Get-ChildItem -Path $dir -Filter '*.lnk' -Recurse | ForEach-Object {
            $sc = $ws.CreateShortcut($_.FullName)
            if ($sc.TargetPath -and $sc.TargetPath.ToLower().EndsWith('.exe')) {
                $shortcuts += [PSCustomObject]@{ name = $_.BaseName; target = $sc.TargetPath }
            }
        }
    }
}
$startApps = @(Get-StartApps | ForEach-Object { [PSCustomObject]@{ name = "$($_.Name)"; app_id = "$($_.AppID)" } })
$appx = @(Get-AppxPackage | ForEach-Object { [PSCustomObject]@{ name = "$($_.Name)"; family = "$($_.PackageFamilyName)"; location = "$($_.InstallLocation)" } })
$uninstall = @()
foreach ($rk in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*', 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*')) {
    Get-ItemProperty $rk | Where-Object { $_.DisplayName } | ForEach-Object {
        $uninstall += [PSCustomObject]@{ name = "$($_.DisplayName)"; icon = "$($_.DisplayIcon)"; location = "$($_.InstallLocation)" }
    }
}
[PSCustomObject]@{ shortcuts = $shortcuts; start_apps = $startApps; appx = $appx; uninstall = $uninstall } | ConvertTo-Json -Depth 4 -Compress
"#;

    let Ok(out) = Command::new("powershell")
        .args(["-NoProfile", "-Command", ps_script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    else {
        return SystemScanSnapshot::default();
    };

    let raw = String::from_utf8_lossy(&out.stdout);
    serde_json::from_str::<SystemScanSnapshot>(raw.trim()).unwrap_or_default()
}

fn query_running_processes() -> Vec<PsProcess> {
    let ps_cmd = "[Console]::OutputEncoding = [System.Text.Encoding]::UTF8; Get-CimInstance Win32_Process | Where-Object { $_.ExecutablePath } | Select-Object @{N='pid';E={[uint32]$_.ProcessId}}, @{N='name';E={$_.Name}}, @{N='exe';E={$_.ExecutablePath}} | ConvertTo-Json -Compress";
    let Ok(out) = Command::new("powershell")
        .args(["-NoProfile", "-Command", ps_cmd])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    else {
        return Vec::new();
    };

    let raw = String::from_utf8_lossy(&out.stdout);
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }
    if let Ok(arr) = serde_json::from_str::<Vec<PsProcess>>(trimmed) {
        arr
    } else if let Ok(single) = serde_json::from_str::<PsProcess>(trimmed) {
        vec![single]
    } else {
        Vec::new()
    }
}

fn existing_exe(raw: &str) -> Option<String> {
    let cleaned = raw.trim().trim_matches('"');
    let exe_part = if let Some(idx) = cleaned.to_ascii_lowercase().find(".exe") {
        &cleaned[..idx + 4]
    } else {
        cleaned
    };
    let p = Path::new(exe_part);
    if p.is_absolute() && p.exists() && p.is_file() {
        Some(p.to_string_lossy().into_owned())
    } else {
        None
    }
}

fn env_join(var: &str, rel: &str) -> Option<String> {
    let base = std::env::var(var).ok()?;
    let full = PathBuf::from(base).join(rel);
    if full.exists() && full.is_file() {
        Some(full.to_string_lossy().into_owned())
    } else {
        None
    }
}

fn find_shortcut_exe(snap: &SystemScanSnapshot, names: &[&str], exe_names: &[&str]) -> Option<String> {
    for sc in &snap.shortcuts {
        let sc_name = sc.name.to_ascii_lowercase();
        let sc_target = sc.target.to_ascii_lowercase();
        let name_match = names.iter().any(|n| sc_name == n.to_ascii_lowercase());
        let exe_match = exe_names
            .iter()
            .any(|e| sc_target.ends_with(&format!("\\{}", e.to_ascii_lowercase())));
        if name_match || exe_match {
            if let Some(valid) = existing_exe(&sc.target) {
                return Some(valid);
            }
        }
    }
    None
}

fn find_uninstall_exe(snap: &SystemScanSnapshot, display_names: &[&str], exe_names: &[&str]) -> Option<String> {
    for u in &snap.uninstall {
        let u_name = u.name.to_ascii_lowercase();
        if !display_names.iter().any(|d| u_name == d.to_ascii_lowercase()) {
            continue;
        }
        if let Some(valid) = existing_exe(&u.icon) {
            let low = valid.to_ascii_lowercase();
            if exe_names.iter().any(|e| low.ends_with(&format!("\\{}", e.to_ascii_lowercase()))) {
                return Some(valid);
            }
        }
        if !u.location.trim().is_empty() {
            for e in exe_names {
                let candidate = Path::new(u.location.trim()).join(e);
                if candidate.exists() && candidate.is_file() {
                    return Some(candidate.to_string_lossy().into_owned());
                }
            }
        }
    }
    None
}

fn find_start_app(snap: &SystemScanSnapshot, app_ids: &[&str]) -> Option<String> {
    for sa in &snap.start_apps {
        if app_ids
            .iter()
            .any(|id| sa.app_id.eq_ignore_ascii_case(id))
        {
            return Some(sa.app_id.clone());
        }
    }
    None
}

struct OfficialDetection {
    client_name: &'static str,
    launch_kind: String, // "exe" | "aumid" | "none"
    exe_path: String,
    app_id: String,
    detection_source: String,
}

fn detect_official_client_for_platform(
    platform_id: &str,
    platform_name: &str,
    snap: &SystemScanSnapshot,
) -> OfficialDetection {
    match platform_id {
        "chatgpt" => {
            if let Some(aumid) = find_start_app(snap, &["OpenAI.Codex_2p2nqsd0c76g0!App"]) {
                return OfficialDetection {
                    client_name: "ChatGPT (OpenAI 桌面版)",
                    launch_kind: "aumid".to_string(),
                    exe_path: String::new(),
                    app_id: aumid,
                    detection_source: "Microsoft Store / StartApps".to_string(),
                };
            }
            for ap in &snap.appx {
                if ap.family.eq_ignore_ascii_case("OpenAI.Codex_2p2nqsd0c76g0") {
                    return OfficialDetection {
                        client_name: "ChatGPT (OpenAI 桌面版)",
                        launch_kind: "aumid".to_string(),
                        exe_path: String::new(),
                        app_id: "OpenAI.Codex_2p2nqsd0c76g0!App".to_string(),
                        detection_source: "Microsoft Store Appx".to_string(),
                    };
                }
            }
            if let Some(exe) = find_shortcut_exe(snap, &["ChatGPT"], &["ChatGPT.exe"]) {
                return OfficialDetection {
                    client_name: "ChatGPT 官方客户端",
                    launch_kind: "exe".to_string(),
                    exe_path: exe,
                    app_id: String::new(),
                    detection_source: "开始菜单快捷方式".to_string(),
                };
            }
            OfficialDetection {
                client_name: "ChatGPT 官方客户端",
                launch_kind: "none".to_string(),
                exe_path: String::new(),
                app_id: String::new(),
                detection_source: String::new(),
            }
        }
        "gemini" => {
            if let Some(exe) = env_join("LOCALAPPDATA", r"Google\Gemini\Gemini.exe")
                .or_else(|| find_shortcut_exe(snap, &["Gemini"], &["Gemini.exe"]))
                .or_else(|| find_uninstall_exe(snap, &["Gemini", "Google Gemini"], &["Gemini.exe"]))
            {
                return OfficialDetection {
                    client_name: "Google Gemini",
                    launch_kind: "exe".to_string(),
                    exe_path: exe,
                    app_id: find_start_app(snap, &["com.google.gemini.windows"]).unwrap_or_default(),
                    detection_source: "LocalAppData / 开始菜单".to_string(),
                };
            }
            if let Some(aumid) = find_start_app(snap, &["com.google.gemini.windows"]) {
                return OfficialDetection {
                    client_name: "Google Gemini",
                    launch_kind: "aumid".to_string(),
                    exe_path: String::new(),
                    app_id: aumid,
                    detection_source: "Windows 已安装应用列表".to_string(),
                };
            }
            OfficialDetection {
                client_name: "Google Gemini",
                launch_kind: "none".to_string(),
                exe_path: String::new(),
                app_id: String::new(),
                detection_source: String::new(),
            }
        }
        "antigravity" => {
            if let Some(exe) = env_join("LOCALAPPDATA", r"Programs\antigravity\Antigravity.exe")
                .or_else(|| find_shortcut_exe(snap, &["Antigravity"], &["Antigravity.exe"]))
                .or_else(|| find_uninstall_exe(snap, &["Antigravity"], &["Antigravity.exe"]))
            {
                return OfficialDetection {
                    client_name: "Antigravity",
                    launch_kind: "exe".to_string(),
                    exe_path: exe,
                    app_id: find_start_app(snap, &["electron.app.Antigravity"]).unwrap_or_default(),
                    detection_source: "LocalAppData / 开始菜单".to_string(),
                };
            }
            if let Some(aumid) = find_start_app(snap, &["electron.app.Antigravity"]) {
                return OfficialDetection {
                    client_name: "Antigravity",
                    launch_kind: "aumid".to_string(),
                    exe_path: String::new(),
                    app_id: aumid,
                    detection_source: "Windows 已安装应用列表".to_string(),
                };
            }
            OfficialDetection {
                client_name: "Antigravity",
                launch_kind: "none".to_string(),
                exe_path: String::new(),
                app_id: String::new(),
                detection_source: String::new(),
            }
        }
        "doubao" => {
            if let Some(exe) = find_shortcut_exe(snap, &["豆包", "Doubao"], &["Doubao.exe"])
                .or_else(|| find_uninstall_exe(snap, &["豆包", "Doubao"], &["Doubao.exe"]))
                .or_else(|| env_join("LOCALAPPDATA", r"Doubao\Doubao.exe"))
            {
                return OfficialDetection {
                    client_name: "豆包桌面版",
                    launch_kind: "exe".to_string(),
                    exe_path: exe,
                    app_id: find_start_app(snap, &["Doubao.ChatApp"]).unwrap_or_default(),
                    detection_source: "开始菜单 / 卸载注册表".to_string(),
                };
            }
            if let Some(aumid) = find_start_app(snap, &["Doubao.ChatApp"]) {
                return OfficialDetection {
                    client_name: "豆包桌面版",
                    launch_kind: "aumid".to_string(),
                    exe_path: String::new(),
                    app_id: aumid,
                    detection_source: "Windows 已安装应用列表".to_string(),
                };
            }
            OfficialDetection {
                client_name: "豆包桌面版",
                launch_kind: "none".to_string(),
                exe_path: String::new(),
                app_id: String::new(),
                detection_source: String::new(),
            }
        }
        "deepseek" => {
            if let Some(exe) =
                find_shortcut_exe(snap, &["DeepSeek Harness", "DeepSeek"], &["DeepSeek Harness.exe", "DeepSeek.exe"])
                    .or_else(|| find_uninstall_exe(snap, &["DeepSeek Harness", "DeepSeek"], &["DeepSeek Harness.exe"]))
            {
                return OfficialDetection {
                    client_name: "DeepSeek Harness",
                    launch_kind: "exe".to_string(),
                    exe_path: exe,
                    app_id: find_start_app(snap, &["com.deepseek.dsh"]).unwrap_or_default(),
                    detection_source: "开始菜单快捷方式".to_string(),
                };
            }
            if let Some(aumid) = find_start_app(snap, &["com.deepseek.dsh"]) {
                return OfficialDetection {
                    client_name: "DeepSeek Harness",
                    launch_kind: "aumid".to_string(),
                    exe_path: String::new(),
                    app_id: aumid,
                    detection_source: "Windows 已安装应用列表".to_string(),
                };
            }
            OfficialDetection {
                client_name: "DeepSeek 官方客户端",
                launch_kind: "none".to_string(),
                exe_path: String::new(),
                app_id: String::new(),
                detection_source: String::new(),
            }
        }
        "workbuddy" => {
            if let Some(exe) = find_shortcut_exe(snap, &["WorkBuddy"], &["WorkBuddy.exe"])
                .or_else(|| find_uninstall_exe(snap, &["WorkBuddy"], &["WorkBuddy.exe"]))
            {
                return OfficialDetection {
                    client_name: "WorkBuddy 国内版",
                    launch_kind: "exe".to_string(),
                    exe_path: exe,
                    app_id: find_start_app(snap, &["WorkBuddy.WorkBuddy"]).unwrap_or_default(),
                    detection_source: "开始菜单 / 安装目录".to_string(),
                };
            }
            if let Some(aumid) = find_start_app(snap, &["WorkBuddy.WorkBuddy"]) {
                return OfficialDetection {
                    client_name: "WorkBuddy 国内版",
                    launch_kind: "aumid".to_string(),
                    exe_path: String::new(),
                    app_id: aumid,
                    detection_source: "Windows 已安装应用列表".to_string(),
                };
            }
            OfficialDetection {
                client_name: "WorkBuddy 国内版",
                launch_kind: "none".to_string(),
                exe_path: String::new(),
                app_id: String::new(),
                detection_source: String::new(),
            }
        }
        "workbuddy_ai" => {
            if let Some(exe) = find_shortcut_exe(snap, &["WorkBuddy AI"], &["WorkBuddyAI.exe"])
                .or_else(|| find_uninstall_exe(snap, &["WorkBuddy AI"], &["WorkBuddyAI.exe"]))
            {
                return OfficialDetection {
                    client_name: "WorkBuddy AI",
                    launch_kind: "exe".to_string(),
                    exe_path: exe,
                    app_id: find_start_app(snap, &["WorkBuddy.WorkBuddyAI"]).unwrap_or_default(),
                    detection_source: "开始菜单 / 安装目录".to_string(),
                };
            }
            if let Some(aumid) = find_start_app(snap, &["WorkBuddy.WorkBuddyAI"]) {
                return OfficialDetection {
                    client_name: "WorkBuddy AI",
                    launch_kind: "aumid".to_string(),
                    exe_path: String::new(),
                    app_id: aumid,
                    detection_source: "Windows 已安装应用列表".to_string(),
                };
            }
            OfficialDetection {
                client_name: "WorkBuddy AI",
                launch_kind: "none".to_string(),
                exe_path: String::new(),
                app_id: String::new(),
                detection_source: String::new(),
            }
        }
        "claude" => {
            if let Some(exe) = find_shortcut_exe(snap, &["Claude"], &["Claude.exe"])
                .or_else(|| env_join("LOCALAPPDATA", r"AnthropicClaude\Claude.exe"))
                .or_else(|| find_uninstall_exe(snap, &["Claude"], &["Claude.exe"]))
            {
                return OfficialDetection {
                    client_name: "Claude 官方客户端",
                    launch_kind: "exe".to_string(),
                    exe_path: exe,
                    app_id: String::new(),
                    detection_source: "LocalAppData / 开始菜单".to_string(),
                };
            }
            OfficialDetection {
                client_name: "Claude 官方客户端",
                launch_kind: "none".to_string(),
                exe_path: String::new(),
                app_id: String::new(),
                detection_source: String::new(),
            }
        }
        "kimi" => {
            if let Some(exe) = find_shortcut_exe(snap, &["Kimi"], &["Kimi.exe"])
                .or_else(|| find_uninstall_exe(snap, &["Kimi"], &["Kimi.exe"]))
            {
                return OfficialDetection {
                    client_name: "Kimi 官方客户端",
                    launch_kind: "exe".to_string(),
                    exe_path: exe,
                    app_id: String::new(),
                    detection_source: "开始菜单 / 安装目录".to_string(),
                };
            }
            OfficialDetection {
                client_name: "Kimi 官方客户端",
                launch_kind: "none".to_string(),
                exe_path: String::new(),
                app_id: String::new(),
                detection_source: String::new(),
            }
        }
        "qianwen" => {
            if let Some(exe) = find_shortcut_exe(snap, &["通义千问", "Qwen"], &["Tongyi.exe", "Qianwen.exe"]) {
                return OfficialDetection {
                    client_name: "通义千问官方客户端",
                    launch_kind: "exe".to_string(),
                    exe_path: exe,
                    app_id: String::new(),
                    detection_source: "开始菜单快捷方式".to_string(),
                };
            }
            OfficialDetection {
                client_name: "通义千问官方客户端",
                launch_kind: "none".to_string(),
                exe_path: String::new(),
                app_id: String::new(),
                detection_source: String::new(),
            }
        }
        "yuanbao" => {
            if let Some(exe) = find_shortcut_exe(snap, &["腾讯元宝", "Yuanbao"], &["Yuanbao.exe", "TencentYuanbao.exe"]) {
                return OfficialDetection {
                    client_name: "腾讯元宝官方客户端",
                    launch_kind: "exe".to_string(),
                    exe_path: exe,
                    app_id: String::new(),
                    detection_source: "开始菜单快捷方式".to_string(),
                };
            }
            OfficialDetection {
                client_name: "腾讯元宝官方客户端",
                launch_kind: "none".to_string(),
                exe_path: String::new(),
                app_id: String::new(),
                detection_source: String::new(),
            }
        }
        _ => {
            let display_name: &'static str = match platform_id {
                "muse" => "Muse 客户端",
                "cue" => "Cue 客户端",
                "grok" => "Grok 客户端",
                _ => Box::leak(format!("{} 客户端", platform_name).into_boxed_str()),
            };
            OfficialDetection {
                client_name: display_name,
                launch_kind: "none".to_string(),
                exe_path: String::new(),
                app_id: String::new(),
                detection_source: String::new(),
            }
        }
    }
}

pub fn scan_and_sync_desktop_clients(db: &Database) -> Result<Vec<DesktopClientDto>, String> {
    let platforms = db.list_platforms()?;
    let existing: HashMap<String, DesktopClientDto> = db
        .list_desktop_clients()?
        .into_iter()
        .map(|c| (c.platform_id.clone(), c))
        .collect();
    let snap = run_system_client_scan();
    let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    let mut out = Vec::new();
    for plat in &platforms {
        if let Some(prev) = existing.get(&plat.platform_id) {
            if prev.manual_override && !prev.exe_path.is_empty() {
                let valid = existing_exe(&prev.exe_path).is_some();
                let updated = DesktopClientDto {
                    install_status: if valid {
                        "manual".to_string()
                    } else {
                        "not_detected".to_string()
                    },
                    last_checked_at: now.clone(),
                    is_running: false,
                    ..prev.clone()
                };
                db.upsert_desktop_client(&updated)?;
                out.push(updated);
                continue;
            }
        }

        let det = detect_official_client_for_platform(
            &plat.platform_id,
            &plat.platform_name,
            &snap,
        );
        let status = if det.launch_kind == "none" {
            "not_detected".to_string()
        } else {
            "detected".to_string()
        };

        let dto = DesktopClientDto {
            platform_id: plat.platform_id.clone(),
            client_name: det.client_name.to_string(),
            install_status: status,
            launch_kind: det.launch_kind,
            exe_path: det.exe_path,
            app_id: det.app_id,
            detection_source: det.detection_source,
            manual_override: false,
            multi_instance_supported: false,
            is_running: false,
            last_checked_at: now.clone(),
        };
        db.upsert_desktop_client(&dto)?;
        out.push(dto);
    }

    attach_running_flags(&mut out);
    Ok(out)
}

pub fn get_desktop_clients_with_status(db: &Database) -> Result<Vec<DesktopClientDto>, String> {
    let mut list = db.list_desktop_clients()?;
    if list.is_empty() {
        return scan_and_sync_desktop_clients(db);
    }
    attach_running_flags(&mut list);
    Ok(list)
}

fn find_matching_pids_for_client(
    client: &DesktopClientDto,
    procs: &[PsProcess],
    appx_locations: &[String],
) -> Vec<u32> {
    if client.launch_kind == "exe" && !client.exe_path.trim().is_empty() {
        let target_exe = client.exe_path.trim().to_ascii_lowercase();
        return procs
            .iter()
            .filter(|p| p.exe.to_ascii_lowercase() == target_exe)
            .map(|p| p.pid)
            .collect();
    }
    if client.launch_kind == "aumid" && !client.app_id.trim().is_empty() {
        let family_prefix = client
            .app_id
            .split('!')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        return procs
            .iter()
            .filter(|p| {
                let exe_low = p.exe.to_ascii_lowercase();
                appx_locations.iter().any(|loc| exe_low.starts_with(loc))
                    || (!family_prefix.is_empty()
                        && family_prefix.contains("openai.codex")
                        && (exe_low.contains("openai.codex") || p.name.eq_ignore_ascii_case("ChatGPT.exe")))
            })
            .map(|p| p.pid)
            .collect();
    }
    Vec::new()
}

fn query_appx_locations_map() -> HashMap<String, Vec<String>> {
    let ps = "Get-AppxPackage | Select-Object PackageFamilyName, InstallLocation | ConvertTo-Json -Compress";
    let Ok(out) = Command::new("powershell")
        .args(["-NoProfile", "-Command", ps])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    else {
        return HashMap::new();
    };
    let raw = String::from_utf8_lossy(&out.stdout);
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(raw.trim()) {
        let arr = match val {
            serde_json::Value::Array(a) => a,
            o @ serde_json::Value::Object(_) => vec![o],
            _ => vec![],
        };
        for item in arr {
            let fam = item
                .get("PackageFamilyName")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            let loc = item
                .get("InstallLocation")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if !fam.is_empty() && !loc.is_empty() {
                map.entry(fam).or_default().push(loc);
            }
        }
    }
    map
}

pub fn attach_running_flags(clients: &mut [DesktopClientDto]) {
    let procs = query_running_processes();
    let has_aumid = clients.iter().any(|c| c.launch_kind == "aumid");
    let appx_map = if has_aumid {
        query_appx_locations_map()
    } else {
        HashMap::new()
    };

    for c in clients.iter_mut() {
        let locs = if c.launch_kind == "aumid" {
            let fam = c.app_id.split('!').next().unwrap_or("").to_ascii_lowercase();
            appx_map.get(&fam).cloned().unwrap_or_default()
        } else {
            Vec::new()
        };
        c.is_running = !find_matching_pids_for_client(c, &procs, &locs).is_empty();
    }
}

pub fn set_manual_client_path(
    db: &Database,
    platform_id: &str,
    exe_path_raw: &str,
) -> Result<Vec<DesktopClientDto>, String> {
    let valid_path = validate_local_application_exe(exe_path_raw)?;
    let platforms = db.list_platforms()?;
    let plat = platforms
        .into_iter()
        .find(|p| p.platform_id == platform_id)
        .ok_or_else(|| format!("未找到平台: {}", platform_id))?;

    let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    let dto = DesktopClientDto {
        platform_id: platform_id.to_string(),
        client_name: format!("{} (手动关联)", plat.platform_name),
        install_status: "manual".to_string(),
        launch_kind: "exe".to_string(),
        exe_path: valid_path.to_string_lossy().into_owned(),
        app_id: String::new(),
        detection_source: "用户手动选择".to_string(),
        manual_override: true,
        multi_instance_supported: false,
        is_running: false,
        last_checked_at: now,
    };
    db.upsert_desktop_client(&dto)?;
    get_desktop_clients_with_status(db)
}

pub fn clear_manual_client_override(
    db: &Database,
    platform_id: &str,
) -> Result<Vec<DesktopClientDto>, String> {
    let mut existing = db.list_desktop_clients()?;
    if let Some(item) = existing.iter_mut().find(|c| c.platform_id == platform_id) {
        item.manual_override = false;
        db.upsert_desktop_client(item)?;
    }
    scan_and_sync_desktop_clients(db)
}

pub fn launch_or_activate_desktop_client(
    db: &Database,
    platform_id: &str,
) -> Result<LaunchActionResultDto, String> {
    let clients = get_desktop_clients_with_status(db)?;
    let client = clients
        .into_iter()
        .find(|c| c.platform_id == platform_id)
        .ok_or_else(|| "尚未检测桌面客户端，请先点击「重新检测」".to_string())?;

    if client.install_status == "not_detected" || client.launch_kind == "none" {
        return Err(format!(
            "未检测到「{}」的官方 Windows 客户端，请先在编辑界面手动关联本地程序或改用浏览器方式打开",
            client.client_name
        ));
    }

    let procs = query_running_processes();
    let locs = if client.launch_kind == "aumid" {
        let fam = client
            .app_id
            .split('!')
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        query_appx_locations_map()
            .get(&fam)
            .cloned()
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    let running_pids = find_matching_pids_for_client(&client, &procs, &locs);
    if !running_pids.is_empty() {
        let _ = activate_any_window_for_pids(&running_pids);
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        return Ok(LaunchActionResultDto {
            action: "activated_existing".to_string(),
            launched_at: now,
            message: format!("「{}」已在运行，已恢复并切换至前台窗口", client.client_name),
        });
    }

    match client.launch_kind.as_str() {
        "exe" => {
            let valid = validate_local_application_exe(&client.exe_path)?;
            Command::new(&valid)
                .spawn()
                .map_err(|e| format!("启动桌面客户端失败 ({}): {}", valid.display(), e))?;
        }
        "aumid" => {
            let target_uri = format!("shell:AppsFolder\\{}", client.app_id.trim());
            Command::new("explorer.exe")
                .arg(&target_uri)
                .spawn()
                .map_err(|e| format!("启动 Store 客户端失败 ({}): {}", client.app_id, e))?;
        }
        _ => return Err("客户端启动类型无效".to_string()),
    }

    let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    Ok(LaunchActionResultDto {
        action: "launched_new".to_string(),
        launched_at: now,
        message: format!("已启动桌面客户端「{}」", client.client_name),
    })
}

pub fn launch_or_activate_custom_exe(exe_path_raw: &str) -> Result<LaunchActionResultDto, String> {
    let valid = validate_local_application_exe(exe_path_raw)?;
    let target_low = valid.to_string_lossy().to_ascii_lowercase();
    let procs = query_running_processes();
    let running_pids: Vec<u32> = procs
        .iter()
        .filter(|p| p.exe.to_ascii_lowercase() == target_low)
        .map(|p| p.pid)
        .collect();

    if !running_pids.is_empty() {
        let _ = activate_any_window_for_pids(&running_pids);
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        return Ok(LaunchActionResultDto {
            action: "activated_existing".to_string(),
            launched_at: now,
            message: format!(
                "程序「{}」已在运行，已恢复并切换至前台窗口",
                valid.file_name().and_then(|n| n.to_str()).unwrap_or("自定义程序")
            ),
        });
    }

    Command::new(&valid)
        .spawn()
        .map_err(|e| format!("启动自定义程序失败 ({}): {}", valid.display(), e))?;

    let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    Ok(LaunchActionResultDto {
        action: "launched_new".to_string(),
        launched_at: now,
        message: format!(
            "已启动本地程序「{}」",
            valid.file_name().and_then(|n| n.to_str()).unwrap_or("自定义程序")
        ),
    })
}
