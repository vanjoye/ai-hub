use crate::db::Database;
use crate::models::*;
use chrono::Local;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// Desensitized Backup Payload:
/// Includes management metadata (platforms, groups, tags, accounts, subscriptions, usage_records,
/// prompts, prompt_categories, settings, and proxy endpoints WITHOUT passwords).
/// Explicitly excludes browser login cookies/profiles and DPAPI proxy passwords (Section 12).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SafeBackupPayload {
    pub app_name: String,
    pub app_version: String,
    pub schema_version: i64,
    pub exported_at: String,
    pub security_notice: String,
    pub platforms: Vec<PlatformDto>,
    pub groups: Vec<GroupDto>,
    pub proxies_without_passwords: Vec<ProxyConfigDto>,
    pub accounts: Vec<AccountDto>,
    pub prompt_categories: Vec<PromptCategoryDto>,
    pub prompts: Vec<PromptDto>,
    pub settings: HashMap<String, String>,
}

pub fn export_safe_backup(db: &Database) -> Result<String, String> {
    let backups_dir = db.data_root.join("backups");
    fs::create_dir_all(&backups_dir)
        .map_err(|e| format!("创建备份目录失败: {}", e))?;

    let mut proxies = db.list_proxies()?;
    for px in &mut proxies {
        // Never export password status as usable credential; passwords are excluded by design
        px.has_password = false;
    }

    let payload = SafeBackupPayload {
        app_name: "AI Hub (智匣)".to_string(),
        app_version: "1.0.0".to_string(),
        schema_version: db.schema_version()?,
        exported_at: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
        security_notice: "本备份仅包含账号管理结构、提示词与常规设置，不包含任何浏览器 Cookie 登录数据及代理密码。".to_string(),
        platforms: db.list_platforms()?,
        groups: db.list_groups()?,
        proxies_without_passwords: proxies,
        accounts: db.list_accounts()?,
        prompt_categories: db.list_prompt_categories()?,
        prompts: db.list_prompts()?,
        settings: db.get_settings_map()?,
    };

    let file_name = format!(
        "aihub-backup-{}.json",
        Local::now().format("%Y%m%d-%H%M%S")
    );
    let out_path = backups_dir.join(file_name);
    let json_text = serde_json::to_string_pretty(&payload)
        .map_err(|e| format!("序列化备份 JSON 失败: {}", e))?;
    fs::write(&out_path, json_text).map_err(|e| format!("写入备份文件失败: {}", e))?;
    Ok(out_path.to_string_lossy().into_owned())
}

pub fn list_backup_files(db: &Database) -> Result<Vec<String>, String> {
    let dir = db.data_root.join("backups");
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .map_err(|e| format!("读取备份目录失败: {}", e))?
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
        .collect();
    files.sort();
    files.reverse();
    Ok(files
        .into_iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect())
}

pub fn restore_safe_backup(db: &Database, file_path: &str) -> Result<usize, String> {
    let raw = fs::read_to_string(file_path)
        .map_err(|e| format!("读取备份文件失败 ({}): {}", file_path, e))?;
    let payload: SafeBackupPayload = serde_json::from_str(&raw)
        .map_err(|e| format!("备份文件格式无效或已损坏: {}", e))?;

    let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    {
        let mut conn = db.connect()?;
        let tx = conn
            .transaction()
            .map_err(|e| format!("开启备份恢复事务失败: {}", e))?;

        for p in &payload.platforms {
            tx.execute(
                "INSERT OR IGNORE INTO platforms
                 (platform_id, platform_name, official_url, icon, color, category, sort_order, enabled, is_builtin, notes, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)",
                params![
                    p.platform_id,
                    p.platform_name,
                    p.official_url,
                    p.icon,
                    p.color,
                    p.category,
                    p.sort_order,
                    if p.enabled { 1 } else { 0 },
                    if p.is_builtin { 1 } else { 0 },
                    p.notes,
                    now
                ],
            )
            .map_err(|e| format!("恢复平台记录失败: {}", e))?;
        }

        for g in &payload.groups {
            tx.execute(
                "INSERT OR IGNORE INTO account_groups (id, name, color, sort_order, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![g.id, g.name, g.color, g.sort_order, now],
            )
            .map_err(|e| format!("恢复分组失败: {}", e))?;
        }

        for px in &payload.proxies_without_passwords {
            tx.execute(
                "INSERT OR IGNORE INTO proxy_configs
                 (id, name, proxy_type, host, port, username, password_encrypted, notes, sort_order, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, '', ?7, ?8, ?9, ?9)",
                params![
                    px.id,
                    px.name,
                    px.proxy_type,
                    px.host,
                    px.port as i64,
                    px.username,
                    px.notes,
                    px.sort_order,
                    now
                ],
            )
            .map_err(|e| format!("恢复代理配置失败: {}", e))?;
        }

        for cat in &payload.prompt_categories {
            tx.execute(
                "INSERT OR IGNORE INTO prompt_categories (id, name, sort_order, is_builtin, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    cat.id,
                    cat.name,
                    cat.sort_order,
                    if cat.is_builtin { 1 } else { 0 },
                    now
                ],
            )
            .map_err(|e| format!("恢复提示词分类失败: {}", e))?;
        }

        for pr in &payload.prompts {
            let tags_json = serde_json::to_string(&pr.tags).unwrap_or_else(|_| "[]".to_string());
            tx.execute(
                "INSERT OR IGNORE INTO prompts
                 (id, category_id, title, content, tags_json, is_favorite, sort_order, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7, ?7)",
                params![
                    pr.id,
                    pr.category_id,
                    pr.title,
                    pr.content,
                    tags_json,
                    if pr.is_favorite { 1 } else { 0 },
                    now
                ],
            )
            .map_err(|e| format!("恢复提示词失败: {}", e))?;
        }

        tx.commit().map_err(|e| format!("提交恢复事务失败: {}", e))?;
    }

    let existing_ids: std::collections::HashSet<String> = db
        .list_accounts()?
        .into_iter()
        .map(|a| a.id)
        .collect();

    let mut restored_accounts = 0usize;
    for acc in payload.accounts {
        if existing_ids.contains(&acc.id) {
            continue;
        }
        // Re-insert preserving original id and profile_uuid so existing local profile folders reconnect seamlessly
        let conn = db.connect()?;
        let effective_launch_mode = if acc.launch_mode.trim().is_empty() {
            if acc.window_mode == "app" {
                "browser_app".to_string()
            } else {
                "browser_isolated".to_string()
            }
        } else {
            acc.launch_mode.clone()
        };
        conn.execute(
            "INSERT OR IGNORE INTO accounts (
                id, platform_id, nickname, notes, email, group_id,
                browser, window_mode, launch_mode, custom_exe_path, network_mode, proxy_config_id, custom_url,
                is_favorite, is_pinned, is_archived, sort_order, profile_uuid,
                last_launched_at, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21)",
            params![
                acc.id,
                acc.platform_id,
                acc.nickname,
                acc.notes,
                acc.email,
                acc.group_id,
                acc.browser,
                acc.window_mode,
                effective_launch_mode,
                acc.custom_exe_path,
                acc.network_mode,
                acc.proxy_config_id,
                acc.custom_url,
                if acc.is_favorite { 1 } else { 0 },
                if acc.is_pinned { 1 } else { 0 },
                if acc.is_archived { 1 } else { 0 },
                acc.sort_order,
                acc.profile_uuid,
                acc.last_launched_at,
                acc.created_at,
                now
            ],
        )
        .map_err(|e| format!("恢复账号 `{}` 失败: {}", acc.nickname, e))?;

        let _ = fs::create_dir_all(db.data_root.join("profiles").join(&acc.profile_uuid));
        restored_accounts += 1;
    }

    Ok(restored_accounts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn test_backup_strips_proxy_passwords_and_restores() {
        let root1 = std::env::temp_dir().join(format!("aihub_bk1_{}", Uuid::new_v4().simple()));
        let db1 = Database::open(&root1).unwrap();

        db1.upsert_proxy(ProxyConfigInput {
            id: None,
            name: "测试认证节点".to_string(),
            proxy_type: "socks5".to_string(),
            host: "127.0.0.1".to_string(),
            port: 1080,
            username: "user01".to_string(),
            password: "TOP_SECRET_PASSWORD_999".to_string(),
            keep_existing_password: false,
            notes: "".to_string(),
        })
        .unwrap();

        db1.upsert_account(AccountInput {
            id: None,
            platform_id: "claude".to_string(),
            nickname: "Claude 备份测试号".to_string(),
            notes: "".to_string(),
            email: "".to_string(),
            group_id: "grp-code".to_string(),
            tag_names: vec![],
            plan_type: "Pro".to_string(),
            start_date: "".to_string(),
            expire_date: "2027-01-20".to_string(),
            custom_reset_time: "".to_string(),
            quota_status: "unknown".to_string(),
            quota_text: "".to_string(),
            launch_mode: "browser_isolated".to_string(),
            custom_exe_path: "".to_string(),
            browser: "edge".to_string(),
            window_mode: "standard".to_string(),
            network_mode: "system".to_string(),
            proxy_config_id: "".to_string(),
            custom_url: "".to_string(),
            is_favorite: true,
            is_pinned: false,
        })
        .unwrap();

        let backup_path = export_safe_backup(&db1).unwrap();
        let raw_json = fs::read_to_string(&backup_path).unwrap();
        assert!(!raw_json.contains("TOP_SECRET_PASSWORD_999"));
        assert!(!raw_json.contains("dpapi:"));

        let root2 = std::env::temp_dir().join(format!("aihub_bk2_{}", Uuid::new_v4().simple()));
        let db2 = Database::open(&root2).unwrap();
        let restored_cnt = restore_safe_backup(&db2, &backup_path).unwrap();
        assert_eq!(restored_cnt, 1);
        assert_eq!(db2.list_accounts().unwrap().len(), 1);

        let _ = fs::remove_dir_all(&root1);
        let _ = fs::remove_dir_all(&root2);
    }
}
