#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backup;
mod browser;
mod db;
mod desktop_client;
mod logger;
mod models;
mod network;
mod tray;
mod usage;
mod validation;
mod win32;

use backup::{export_safe_backup, list_backup_files, restore_safe_backup};
use browser::{
    auto_detect_chrome, auto_detect_edge, close_all_managed_browsers,
    close_isolated_account_window, create_account_desktop_shortcut,
    get_accounts_runtime_snapshot, open_or_activate_account, open_or_activate_account_with_browser,
    profile_dir_for_uuid, resolve_effective_browser_exe, switch_to_running_account_window,
    tile_selected_accounts, ProcessTracker,
};
use db::{persist_data_root_choice, resolve_data_root, Database, CURRENT_SCHEMA_VERSION};
use desktop_client::{
    clear_manual_client_override, get_desktop_clients_with_status,
    launch_or_activate_custom_exe, launch_or_activate_desktop_client,
    scan_and_sync_desktop_clients, set_manual_client_path,
};
use logger::write_app_log;
use models::*;
use network::{check_proxy_by_id, run_manual_ip_test};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, Size, State, WindowEvent};
use tray::{refresh_tray_menu, setup_system_tray, show_main_window};
use validation::validate_browser_executable;

pub struct AppState {
    pub data_root: Mutex<PathBuf>,
    pub tracker: ProcessTracker,
    pub allow_exit: AtomicBool,
}

impl AppState {
    pub fn db(&self) -> Result<Database, String> {
        let root = self.data_root.lock().unwrap().clone();
        Database::open(&root)
    }

    pub fn root(&self) -> PathBuf {
        self.data_root.lock().unwrap().clone()
    }

    pub fn mark_allow_exit(&self) {
        self.allow_exit.store(true, Ordering::SeqCst);
    }
}

fn build_system_overview(db: &Database) -> Result<SystemOverviewDto, String> {
    let settings = db.get_settings_map()?;
    let dpapi_ready = win32::dpapi_encrypt("zhixia-dpapi-probe")
        .and_then(|enc| win32::dpapi_decrypt(&enc))
        .map(|dec| dec == "zhixia-dpapi-probe")
        .unwrap_or(false);

    Ok(SystemOverviewDto {
        detected_edge_path: auto_detect_edge().map(|p| p.to_string_lossy().into_owned()),
        detected_chrome_path: auto_detect_chrome().map(|p| p.to_string_lossy().into_owned()),
        effective_edge_path: resolve_effective_browser_exe("edge", &settings)
            .ok()
            .map(|p| p.to_string_lossy().into_owned()),
        effective_chrome_path: resolve_effective_browser_exe("chrome", &settings)
            .ok()
            .map(|p| p.to_string_lossy().into_owned()),
        data_root: db.data_root.to_string_lossy().into_owned(),
        dpapi_ready,
        schema_version: db.schema_version().unwrap_or(CURRENT_SCHEMA_VERSION),
    })
}

#[tauri::command]
fn get_bootstrap_bundle(state: State<'_, AppState>) -> Result<BootstrapBundleDto, String> {
    let db = state.db()?;
    let platforms = db.list_platforms()?;
    let desktop_clients = get_desktop_clients_with_status(&db)?;
    let accounts = db.list_accounts()?;
    let runtimes = get_accounts_runtime_snapshot(&db.data_root, &accounts);
    let groups = db.list_groups()?;
    let tags = db.list_tags()?;
    let proxies = db.list_proxies()?;
    let prompts = db.list_prompts()?;
    let prompt_categories = db.list_prompt_categories()?;
    let launch_history = db.list_launch_history(20)?;
    let settings = db.get_settings_map()?;
    let system = build_system_overview(&db)?;

    Ok(BootstrapBundleDto {
        platforms,
        desktop_clients,
        accounts,
        runtimes,
        groups,
        tags,
        proxies,
        prompts,
        prompt_categories,
        launch_history,
        settings,
        system,
    })
}

#[tauri::command]
fn poll_runtime_statuses(state: State<'_, AppState>) -> Result<Vec<AccountRuntimeDto>, String> {
    let db = state.db()?;
    let accounts = db.list_accounts()?;
    Ok(get_accounts_runtime_snapshot(&db.data_root, &accounts))
}

#[tauri::command]
fn save_platform(
    input: PlatformInput,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<PlatformDto>, String> {
    let res = state.db()?.upsert_platform(input)?;
    refresh_tray_menu(&app);
    Ok(res)
}

#[tauri::command]
fn remove_custom_platform(
    platform_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<PlatformDto>, String> {
    state.db()?.delete_custom_platform(&platform_id)
}

#[tauri::command]
fn create_account_group(
    name: String,
    color: String,
    state: State<'_, AppState>,
) -> Result<Vec<GroupDto>, String> {
    state.db()?.create_group(&name, &color)
}

#[tauri::command]
fn save_account(
    input: AccountInput,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AccountDto, String> {
    let db = state.db()?;
    let saved = db.upsert_account(input)?;
    write_app_log(
        &db.data_root,
        "INFO",
        &format!("Saved account id={} platform={}", saved.id, saved.platform_id),
    );
    refresh_tray_menu(&app);
    Ok(saved)
}

#[tauri::command]
fn toggle_account_favorite(
    id: String,
    favorite: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.db()?.set_account_favorite(&id, favorite)?;
    refresh_tray_menu(&app);
    Ok(())
}

#[tauri::command]
fn toggle_account_pinned(
    id: String,
    pinned: bool,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.db()?.set_account_pinned(&id, pinned)
}

#[tauri::command]
fn set_accounts_archive_state(
    ids: Vec<String>,
    archived: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let db = state.db()?;
    if archived {
        // Close running windows when archiving accounts
        for id in &ids {
            if let Ok(acc) = db.get_account(id) {
                let _ = close_isolated_account_window(&db.data_root, &acc.profile_uuid, &state.tracker);
            }
        }
    }
    db.set_accounts_archived(&ids, archived)?;
    refresh_tray_menu(&app);
    Ok(())
}

#[tauri::command]
fn change_account_network(
    id: String,
    network_mode: String,
    proxy_config_id: String,
    state: State<'_, AppState>,
) -> Result<(AccountDto, bool), String> {
    let db = state.db()?;
    let acc = db.update_account_network(&id, &network_mode, &proxy_config_id)?;
    let dir = profile_dir_for_uuid(&db.data_root, &acc.profile_uuid)?;
    let is_running = browser::is_profile_locked_running(&dir);
    Ok((acc, is_running))
}

#[tauri::command]
fn update_accounts_order(
    ordered_ids: Vec<String>,
    state: State<'_, AppState>,
) -> Result<(), String> {
    state.db()?.reorder_accounts(&ordered_ids)
}

#[tauri::command]
fn remove_account(
    id: String,
    delete_browser_data: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    let db = state.db()?;
    let acc = db.get_account(&id)?;
    let _ = close_isolated_account_window(&db.data_root, &acc.profile_uuid, &state.tracker);
    let profile_uuid = db.delete_account(&id)?;

    if delete_browser_data {
        let dir = profile_dir_for_uuid(&db.data_root, &profile_uuid)?;
        if dir.exists() {
            fs::remove_dir_all(&dir)
                .map_err(|e| format!("删除独立浏览器数据目录失败: {}", e))?;
        }
        write_app_log(
            &db.data_root,
            "WARN",
            &format!("Deleted account id={} AND permanently removed profile_uuid={}", id, profile_uuid),
        );
    } else {
        write_app_log(
            &db.data_root,
            "INFO",
            &format!("Deleted account record id={} (retained browser data dir profile_uuid={})", id, profile_uuid),
        );
    }

    refresh_tray_menu(&app);
    Ok(())
}

#[tauri::command]
fn open_account_browser(
    id: String,
    force_new_window: bool,
    override_mode: Option<String>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<LaunchActionResultDto, String> {
    let db = state.db()?;
    let acc = db.get_account(&id)?;
    let res = open_or_activate_account(
        &db,
        &acc,
        &state.tracker,
        force_new_window,
        override_mode.as_deref(),
    )?;
    refresh_tray_menu(&app);
    Ok(res)
}

#[tauri::command]
fn activate_account_window(id: String, state: State<'_, AppState>) -> Result<bool, String> {
    let db = state.db()?;
    let acc = db.get_account(&id)?;
    switch_to_running_account_window(&db, &acc, &state.tracker)
}

#[tauri::command]
fn close_account_browser(
    id: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let db = state.db()?;
    let acc = db.get_account(&id)?;
    let closed = close_isolated_account_window(&db.data_root, &acc.profile_uuid, &state.tracker)?;
    refresh_tray_menu(&app);
    Ok(closed)
}

#[tauri::command]
fn close_all_browsers(app: AppHandle, state: State<'_, AppState>) -> Result<usize, String> {
    let db = state.db()?;
    let count = close_all_managed_browsers(&db, &state.tracker)?;
    refresh_tray_menu(&app);
    Ok(count)
}

#[tauri::command]
fn tile_account_windows(
    account_ids: Vec<String>,
    layout: String,
    state: State<'_, AppState>,
) -> Result<usize, String> {
    let db = state.db()?;
    tile_selected_accounts(&db, &account_ids, &layout, &state.tracker)
}

#[tauri::command]
fn create_desktop_shortcut_cmd(id: String, state: State<'_, AppState>) -> Result<String, String> {
    let acc = state.db()?.get_account(&id)?;
    create_account_desktop_shortcut(&acc)
}

#[tauri::command]
fn open_account_profile_dir(id: String, state: State<'_, AppState>) -> Result<(), String> {
    let db = state.db()?;
    let acc = db.get_account(&id)?;
    let dir = profile_dir_for_uuid(&db.data_root, &acc.profile_uuid)?;
    fs::create_dir_all(&dir).map_err(|e| format!("创建目录失败: {}", e))?;
    Command::new("explorer")
        .arg(&dir)
        .spawn()
        .map_err(|e| format!("打开目录失败: {}", e))?;
    Ok(())
}

#[tauri::command]
fn open_data_root_dir(sub_folder: Option<String>, state: State<'_, AppState>) -> Result<(), String> {
    let base = state.root();
    let target = match sub_folder
        .as_deref()
        .filter(|s| ["profiles", "database", "logs", "backups", "config"].contains(s))
    {
        Some(sub) => base.join(sub),
        None => base,
    };
    fs::create_dir_all(&target).map_err(|e| format!("创建目录失败: {}", e))?;
    Command::new("explorer")
        .arg(&target)
        .spawn()
        .map_err(|e| format!("打开目录失败: {}", e))?;
    Ok(())
}

#[tauri::command]
fn save_proxy_config(
    input: ProxyConfigInput,
    state: State<'_, AppState>,
) -> Result<Vec<ProxyConfigDto>, String> {
    let db = state.db()?;
    let res = db.upsert_proxy(input)?;
    write_app_log(&db.data_root, "INFO", "Updated proxy configuration (DPAPI protected)");
    Ok(res)
}

#[tauri::command]
fn delete_proxy_config(
    id: String,
    state: State<'_, AppState>,
) -> Result<Vec<ProxyConfigDto>, String> {
    state.db()?.delete_proxy(&id)
}

#[tauri::command]
async fn test_proxy_connectivity(
    proxy_id: String,
    state: State<'_, AppState>,
) -> Result<IpTestResultDto, String> {
    let db = state.db()?;
    check_proxy_by_id(&db, &proxy_id).await
}

#[tauri::command]
async fn test_account_ip(
    account_id: String,
    state: State<'_, AppState>,
) -> Result<IpTestResultDto, String> {
    let db = state.db()?;
    let acc = db.get_account(&account_id)?;
    let settings = db.get_settings_map()?;
    let check_url = settings
        .get("ip_check_url")
        .cloned()
        .unwrap_or_else(|| "https://ipwho.is/?lang=zh-CN".to_string());

    let tuple = if acc.network_mode == "proxy" && !acc.proxy_config_id.is_empty() {
        Some(db.get_proxy_secret_tuple(&acc.proxy_config_id)?)
    } else {
        None
    };

    let res = run_manual_ip_test(&acc.network_mode, tuple, &check_url).await?;
    if acc.network_mode == "proxy" && !acc.proxy_config_id.is_empty() {
        let _ = db.update_proxy_test_result(&acc.proxy_config_id, &res.ip, &res.region, res.latency_ms);
    }
    Ok(res)
}

#[tauri::command]
fn create_prompt_category_cmd(
    name: String,
    state: State<'_, AppState>,
) -> Result<Vec<PromptCategoryDto>, String> {
    state.db()?.create_prompt_category(&name)
}

#[tauri::command]
fn save_prompt_cmd(
    input: PromptInput,
    state: State<'_, AppState>,
) -> Result<Vec<PromptDto>, String> {
    state.db()?.upsert_prompt(input)
}

#[tauri::command]
fn delete_prompt_cmd(id: String, state: State<'_, AppState>) -> Result<Vec<PromptDto>, String> {
    state.db()?.delete_prompt(&id)
}

#[tauri::command]
fn import_prompts_json(
    raw_json: String,
    state: State<'_, AppState>,
) -> Result<Vec<PromptDto>, String> {
    let db = state.db()?;
    let items: Vec<PromptInput> = serde_json::from_str(&raw_json)
        .map_err(|e| format!("提示词 JSON 格式无效: {}", e))?;
    for item in items {
        db.upsert_prompt(PromptInput { id: None, ..item })?;
    }
    db.list_prompts()
}

#[tauri::command]
fn update_app_settings(
    updates: HashMap<String, String>,
    state: State<'_, AppState>,
) -> Result<SystemOverviewDto, String> {
    let db = state.db()?;
    if let Some(edge_p) = updates.get("custom_edge_path") {
        if !edge_p.trim().is_empty() {
            validate_browser_executable(edge_p)?;
        }
    }
    if let Some(chrome_p) = updates.get("custom_chrome_path") {
        if !chrome_p.trim().is_empty() {
            validate_browser_executable(chrome_p)?;
        }
    }
    if let Some(ip_url) = updates.get("ip_check_url") {
        if !ip_url.trim().is_empty() {
            validation::validate_http_url(ip_url, false)?;
        }
    }

    for (k, v) in updates {
        db.set_setting(&k, &v)?;
    }
    build_system_overview(&db)
}

#[tauri::command]
fn switch_data_root(new_root: String, state: State<'_, AppState>) -> Result<String, String> {
    let path = persist_data_root_choice(&new_root)?;
    let _ = Database::open(&path)?;
    *state.data_root.lock().unwrap() = path.clone();
    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
fn create_backup_cmd(state: State<'_, AppState>) -> Result<String, String> {
    let db = state.db()?;
    let path = export_safe_backup(&db)?;
    write_app_log(&db.data_root, "INFO", "Created desensitized management backup");
    Ok(path)
}

#[tauri::command]
fn list_backups_cmd(state: State<'_, AppState>) -> Result<Vec<String>, String> {
    list_backup_files(&state.db()?)
}

#[tauri::command]
fn restore_backup_cmd(
    file_path: String,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<usize, String> {
    let db = state.db()?;
    let count = restore_safe_backup(&db, &file_path)?;
    refresh_tray_menu(&app);
    Ok(count)
}

#[tauri::command]
fn execute_app_exit(
    mode: String, // "tray" | "exit_only" | "exit_close_browsers"
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<(), String> {
    match mode.as_str() {
        "tray" => {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.hide();
            }
        }
        "exit_close_browsers" => {
            if let Ok(db) = state.db() {
                let _ = close_all_managed_browsers(&db, &state.tracker);
            }
            state.mark_allow_exit();
            app.exit(0);
        }
        _ => {
            state.mark_allow_exit();
            app.exit(0);
        }
    }
    Ok(())
}

pub(crate) fn dispatch_account_launch(
    db: &Database,
    acc: &AccountDto,
    tracker: &ProcessTracker,
    temp_mode: Option<&str>,
    temp_browser: Option<&str>,
    force_new_window: bool,
) -> Result<LaunchActionResultDto, String> {
    let effective_mode = temp_mode.unwrap_or(&acc.launch_mode);
    match effective_mode {
        "desktop_client" => {
            let res = launch_or_activate_desktop_client(db, &acc.platform_id)?;
            let action_label = if res.action == "activated_existing" {
                "切换桌面客户端"
            } else {
                "启动桌面客户端"
            };
            let ts = db.record_launch_event(acc, action_label)?;
            Ok(LaunchActionResultDto {
                launched_at: ts,
                ..res
            })
        }
        "browser_app" => open_or_activate_account_with_browser(
            db,
            acc,
            tracker,
            force_new_window,
            Some("app"),
            temp_browser,
        ),
        "default_browser" => {
            let valid_url = validation::validate_http_url(&acc.effective_url, false)?;
            win32::open_url_in_default_browser(&valid_url)?;
            let ts = db.record_launch_event(acc, "默认浏览器打开")?;
            Ok(LaunchActionResultDto {
                action: "launched_new".to_string(),
                launched_at: ts,
                message: format!("已使用 Windows 默认浏览器打开「{}」", acc.nickname),
            })
        }
        "custom_exe" => {
            if acc.custom_exe_path.trim().is_empty() {
                return Err("该账号尚未配置自定义 EXE 程序路径，请先编辑或选择本地程序".to_string());
            }
            let res = launch_or_activate_custom_exe(&acc.custom_exe_path)?;
            let action_label = if res.action == "activated_existing" {
                "切换自定义程序"
            } else {
                "启动自定义程序"
            };
            let ts = db.record_launch_event(acc, action_label)?;
            Ok(LaunchActionResultDto {
                launched_at: ts,
                ..res
            })
        }
        _ => open_or_activate_account_with_browser(
            db,
            acc,
            tracker,
            force_new_window,
            Some("standard"),
            temp_browser,
        ),
    }
}

#[tauri::command]
fn launch_account_with_mode(
    id: String,
    temp_mode: Option<String>,
    temp_browser: Option<String>,
    force_new_window: Option<bool>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<LaunchActionResultDto, String> {
    let db = state.db()?;
    let acc = db.get_account(&id)?;
    let res = dispatch_account_launch(
        &db,
        &acc,
        &state.tracker,
        temp_mode.as_deref(),
        temp_browser.as_deref(),
        force_new_window.unwrap_or(false),
    )?;
    refresh_tray_menu(&app);
    Ok(res)
}

#[tauri::command]
fn set_account_default_launch_mode(
    id: String,
    launch_mode: String,
    custom_exe_path: Option<String>,
    state: State<'_, AppState>,
) -> Result<AccountDto, String> {
    let db = state.db()?;
    db.update_account_launch_mode(&id, &launch_mode, custom_exe_path.as_deref())
}

#[tauri::command]
fn detect_desktop_clients(state: State<'_, AppState>) -> Result<Vec<DesktopClientDto>, String> {
    let db = state.db()?;
    scan_and_sync_desktop_clients(&db)
}

#[tauri::command]
fn set_manual_desktop_client(
    platform_id: String,
    exe_path: String,
    state: State<'_, AppState>,
) -> Result<Vec<DesktopClientDto>, String> {
    let db = state.db()?;
    set_manual_client_path(&db, &platform_id, &exe_path)
}

#[tauri::command]
fn clear_manual_desktop_client(
    platform_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<DesktopClientDto>, String> {
    let db = state.db()?;
    clear_manual_client_override(&db, &platform_id)
}

#[tauri::command]
fn test_desktop_client_launch(
    platform_id: String,
    state: State<'_, AppState>,
) -> Result<LaunchActionResultDto, String> {
    let db = state.db()?;
    launch_or_activate_desktop_client(&db, &platform_id)
}

#[tauri::command]
fn test_custom_exe_launch(exe_path: String) -> Result<LaunchActionResultDto, String> {
    launch_or_activate_custom_exe(&exe_path)
}

#[tauri::command]
fn pick_local_exe_cmd(title: Option<String>) -> Result<Option<String>, String> {
    win32::pick_exe_file_dialog(title.as_deref().unwrap_or("选择本地应用程序 (.exe)"))
}

fn try_handle_cli_shortcut_launch() -> bool {
    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--launch") {
        if let Some(account_id) = args.get(pos + 1) {
            let root = resolve_data_root();
            if let Ok(db) = Database::open(&root) {
                if let Ok(acc) = db.get_account(account_id) {
                    let tracker = ProcessTracker::new();
                    let _ = dispatch_account_launch(&db, &acc, &tracker, None, None, false);
                }
            }
            return true;
        }
    }
    false
}

fn main() {
    if try_handle_cli_shortcut_launch() {
        return;
    }

    let initial_root = resolve_data_root();
    let initial_db = Database::open(&initial_root).expect("无法初始化本地 SQLite 数据库");
    let saved_settings = initial_db.get_settings_map().unwrap_or_default();
    write_app_log(&initial_root, "INFO", "AI Hub (Zhixia) V1.1 started");

    tauri::Builder::default()
        .manage(AppState {
            data_root: Mutex::new(initial_root),
            tracker: ProcessTracker::new(),
            allow_exit: AtomicBool::new(false),
        })
        .setup(move |app| {
            let _ = setup_system_tray(app.handle());

            // Restore remembered window dimensions & maximized state (Section 3)
            if let Some(win) = app.get_webview_window("main") {
                let w: f64 = saved_settings
                    .get("window_width")
                    .and_then(|s| s.parse::<f64>().ok())
                    .unwrap_or(1280.0)
                    .max(960.0);
                let h: f64 = saved_settings
                    .get("window_height")
                    .and_then(|s| s.parse::<f64>().ok())
                    .unwrap_or(820.0)
                    .max(640.0);
                let _ = win.set_size(Size::Logical(LogicalSize { width: w, height: h }));
                if saved_settings.get("window_maximized").map(|s| s.as_str()) == Some("true") {
                    let _ = win.maximize();
                }
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            if window.label() != "main" {
                return;
            }
            match event {
                WindowEvent::CloseRequested { api, .. } => {
                    let app = window.app_handle();
                    let state = app.state::<AppState>();
                    if state.allow_exit.load(Ordering::SeqCst) {
                        return;
                    }
                    api.prevent_close();

                    // Persist current window size before hiding or prompting exit
                    if let Ok(db) = state.db() {
                        if let Ok(is_max) = window.is_maximized() {
                            let _ = db.set_setting("window_maximized", if is_max { "true" } else { "false" });
                            if !is_max {
                                if let (Ok(size), Ok(scale)) = (window.inner_size(), window.scale_factor()) {
                                    let lw = (size.width as f64 / scale).round() as i64;
                                    let lh = (size.height as f64 / scale).round() as i64;
                                    if lw >= 960 && lh >= 640 {
                                        let _ = db.set_setting("window_width", &lw.to_string());
                                        let _ = db.set_setting("window_height", &lh.to_string());
                                    }
                                }
                            }
                        }

                        let behavior = db
                            .get_settings_map()
                            .ok()
                            .and_then(|m| m.get("close_behavior").cloned())
                            .unwrap_or_else(|| "ask".to_string());

                        if behavior == "tray" {
                            let _ = window.hide();
                        } else {
                            show_main_window(app);
                            let _ = app.emit("app://exit-requested", ());
                        }
                    }
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_bootstrap_bundle,
            poll_runtime_statuses,
            save_platform,
            remove_custom_platform,
            create_account_group,
            save_account,
            toggle_account_favorite,
            toggle_account_pinned,
            set_accounts_archive_state,
            change_account_network,
            update_accounts_order,
            remove_account,
            open_account_browser,
            launch_account_with_mode,
            set_account_default_launch_mode,
            detect_desktop_clients,
            set_manual_desktop_client,
            clear_manual_desktop_client,
            test_desktop_client_launch,
            test_custom_exe_launch,
            pick_local_exe_cmd,
            activate_account_window,
            close_account_browser,
            close_all_browsers,
            tile_account_windows,
            create_desktop_shortcut_cmd,
            open_account_profile_dir,
            open_data_root_dir,
            save_proxy_config,
            delete_proxy_config,
            test_proxy_connectivity,
            test_account_ip,
            create_prompt_category_cmd,
            save_prompt_cmd,
            delete_prompt_cmd,
            import_prompts_json,
            update_app_settings,
            switch_data_root,
            create_backup_cmd,
            list_backups_cmd,
            restore_backup_cmd,
            execute_app_exit,
        ])
        .run(tauri::generate_context!())
        .expect("运行 AI Hub · 智匣 V1.0 失败");
}
