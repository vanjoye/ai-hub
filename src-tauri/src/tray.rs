use crate::AppState;
use crate::browser::{
    close_all_managed_browsers, get_accounts_runtime_snapshot, open_or_activate_account,
};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, Runtime};

pub const TRAY_ID: &str = "aihub-zhixia-tray";

pub fn show_main_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

pub fn build_dynamic_tray_menu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let state = app.state::<AppState>();
    let accounts = state
        .db()
        .and_then(|db| db.list_accounts())
        .unwrap_or_default();
    let active_accounts: Vec<_> = accounts.into_iter().filter(|a| !a.is_archived).collect();
    let root = state.root();
    let runtimes = get_accounts_runtime_snapshot(&root, &active_accounts);

    let show_item = MenuItem::with_id(app, "show_main", "显示主界面 (AI Hub · 智匣)", true, None::<&str>)?;
    let sep1 = PredefinedMenuItem::separator(app)?;

    // 1. Recent Accounts Submenu
    let mut recent_sorted = active_accounts.clone();
    recent_sorted.retain(|a| !a.last_launched_at.is_empty());
    recent_sorted.sort_by(|a, b| b.last_launched_at.cmp(&a.last_launched_at));
    let recent_sub = Submenu::with_id(app, "sub_recent", "最近使用账号", true)?;
    if recent_sorted.is_empty() {
        let empty = MenuItem::with_id(app, "recent_empty", "暂无最近使用记录", false, None::<&str>)?;
        recent_sub.append(&empty)?;
    } else {
        for acc in recent_sorted.iter().take(6) {
            let item = MenuItem::with_id(
                app,
                format!("acc_open:{}", acc.id),
                format!("{} · {}", acc.platform_name, acc.nickname),
                true,
                None::<&str>,
            )?;
            recent_sub.append(&item)?;
        }
    }

    // 2. Favorite Accounts Submenu
    let favs: Vec<_> = active_accounts.iter().filter(|a| a.is_favorite).collect();
    let fav_sub = Submenu::with_id(app, "sub_fav", "打开收藏账号", true)?;
    if favs.is_empty() {
        let empty = MenuItem::with_id(app, "fav_empty", "暂无收藏账号", false, None::<&str>)?;
        fav_sub.append(&empty)?;
    } else {
        for acc in favs.iter().take(10) {
            let item = MenuItem::with_id(
                app,
                format!("acc_open:{}", acc.id),
                format!("★ {} · {}", acc.platform_name, acc.nickname),
                true,
                None::<&str>,
            )?;
            fav_sub.append(&item)?;
        }
    }

    // 3. Running Accounts Submenu
    let running_ids: std::collections::HashSet<String> = runtimes
        .into_iter()
        .filter(|r| r.is_running)
        .map(|r| r.id)
        .collect();
    let running_accs: Vec<_> = active_accounts
        .iter()
        .filter(|a| running_ids.contains(&a.id))
        .collect();
    let running_sub = Submenu::with_id(
        app,
        "sub_running",
        format!("查看运行中账号 ({})", running_accs.len()),
        true,
    )?;
    if running_accs.is_empty() {
        let empty = MenuItem::with_id(app, "run_empty", "当前无运行中账号", false, None::<&str>)?;
        running_sub.append(&empty)?;
    } else {
        for acc in running_accs {
            let item = MenuItem::with_id(
                app,
                format!("acc_open:{}", acc.id),
                format!("● 切换至: {} ({})", acc.nickname, acc.platform_name),
                true,
                None::<&str>,
            )?;
            running_sub.append(&item)?;
        }
    }

    let sep2 = PredefinedMenuItem::separator(app)?;
    let ask_exit = MenuItem::with_id(app, "exit_dialog", "退出软件...", true, None::<&str>)?;
    let exit_manager_only = MenuItem::with_id(app, "exit_only", "仅退出管理器", true, None::<&str>)?;
    let exit_with_browsers = MenuItem::with_id(
        app,
        "exit_close_browsers",
        "关闭受管浏览器窗口后退出",
        true,
        None::<&str>,
    )?;

    Menu::with_items(
        app,
        &[
            &show_item,
            &sep1,
            &recent_sub,
            &fav_sub,
            &running_sub,
            &sep2,
            &ask_exit,
            &exit_manager_only,
            &exit_with_browsers,
        ],
    )
}

pub fn refresh_tray_menu<R: Runtime>(app: &AppHandle<R>) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        if let Ok(menu) = build_dynamic_tray_menu(app) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

pub fn setup_system_tray<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let menu = build_dynamic_tray_menu(app)?;
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("AI Hub · 智匣 V1.0")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| {
            let id = event.id().as_ref();
            if id == "show_main" {
                show_main_window(app);
            } else if id == "exit_dialog" {
                show_main_window(app);
                let _ = app.emit("app://exit-requested", ());
            } else if id == "exit_only" {
                let state = app.state::<AppState>();
                state.mark_allow_exit();
                app.exit(0);
            } else if id == "exit_close_browsers" {
                let state = app.state::<AppState>();
                if let Ok(db) = state.db() {
                    let _ = close_all_managed_browsers(&db, &state.tracker);
                }
                state.mark_allow_exit();
                app.exit(0);
            } else if let Some(acc_id) = id.strip_prefix("acc_open:") {
                let state = app.state::<AppState>();
                if let Ok(db) = state.db() {
                    if let Ok(acc) = db.get_account(acc_id) {
                        let _ = open_or_activate_account(&db, &acc, &state.tracker, false, None);
                        let _ = app.emit("app://refresh-data", ());
                    }
                }
                refresh_tray_menu(app);
            }
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;
    Ok(())
}
