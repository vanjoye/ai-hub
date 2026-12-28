use crate::models::*;
use crate::usage::{LocalHonestUsageProvider, ManualUsageRecord, UsageProvider};
use crate::validation::{
    validate_data_root_path, validate_http_url, validate_local_application_exe, validate_profile_uuid,
};
use crate::win32::{dpapi_decrypt, dpapi_encrypt};
use chrono::{Local, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub const CURRENT_SCHEMA_VERSION: i64 = 2;

pub fn bootstrap_config_dir() -> PathBuf {
    std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."))
        .join("AIHub")
        .join("config")
}

/// Resolve the active AIHub data root and ensure the 5 standard subdirectories exist:
/// `profiles/`, `database/`, `logs/`, `backups/`, `config/`.
/// Defaults to `D:\AIHub` when `D:\` exists (per user D-drive deployment preference), else `%LOCALAPPDATA%\AIHub`.
pub fn resolve_data_root() -> PathBuf {
    let boot_file = bootstrap_config_dir().join("bootstrap.json");
    if let Ok(raw) = fs::read_to_string(&boot_file) {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(custom) = val.get("dataRoot").and_then(|v| v.as_str()) {
                if let Ok(valid_path) = validate_data_root_path(custom) {
                    if ensure_standard_dirs(&valid_path).is_ok() {
                        return valid_path;
                    }
                }
            }
        }
    }

    let default_root = if Path::new("D:\\").exists() {
        PathBuf::from("D:\\AIHub")
    } else {
        std::env::var("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("AIHub")
    };
    let _ = ensure_standard_dirs(&default_root);
    default_root
}

pub fn ensure_standard_dirs(root: &Path) -> Result<(), String> {
    for sub in ["profiles", "database", "logs", "backups", "config"] {
        fs::create_dir_all(root.join(sub))
            .map_err(|e| format!("创建目录 {} 失败: {}", root.join(sub).display(), e))?;
    }
    Ok(())
}

pub fn persist_data_root_choice(new_root: &str) -> Result<PathBuf, String> {
    let validated = validate_data_root_path(new_root)?;
    ensure_standard_dirs(&validated)?;

    let cfg_dir = bootstrap_config_dir();
    fs::create_dir_all(&cfg_dir).map_err(|e| format!("创建引导配置目录失败: {}", e))?;
    let payload = serde_json::json!({
        "dataRoot": validated.to_string_lossy(),
        "updatedAt": Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
    });
    fs::write(
        cfg_dir.join("bootstrap.json"),
        serde_json::to_string_pretty(&payload).unwrap_or_default(),
    )
    .map_err(|e| format!("写入引导配置失败: {}", e))?;
    Ok(validated)
}

fn calc_days_remaining(expire_date: &str) -> Option<i64> {
    let trimmed = expire_date.trim();
    if trimmed.is_empty() {
        return None;
    }
    let target = NaiveDate::parse_from_str(trimmed, "%Y-%m-%d").ok()?;
    let today = Local::now().date_naive();
    Some((target - today).num_days())
}

pub struct Database {
    pub data_root: PathBuf,
    pub db_path: PathBuf,
}

impl Database {
    pub fn open(data_root: &Path) -> Result<Self, String> {
        ensure_standard_dirs(data_root)?;
        let db_path = data_root.join("database").join("aihub.db");
        let db = Self {
            data_root: data_root.to_path_buf(),
            db_path,
        };
        db.run_migrations()?;
        Ok(db)
    }

    pub fn connect(&self) -> Result<Connection, String> {
        let conn = Connection::open(&self.db_path)
            .map_err(|e| format!("打开本地 SQLite 数据库失败: {}", e))?;
        conn.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;")
            .map_err(|e| format!("设置 SQLite PRAGMA 失败: {}", e))?;
        Ok(conn)
    }

    fn run_migrations(&self) -> Result<(), String> {
        let mut conn = self.connect()?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_migrations (
                version INTEGER PRIMARY KEY,
                description TEXT NOT NULL,
                applied_at TEXT NOT NULL
            );",
        )
        .map_err(|e| format!("初始化迁移表失败: {}", e))?;

        let current_ver: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);

        if current_ver < 1 {
            let tx = conn
                .transaction()
                .map_err(|e| format!("开启数据库迁移事务失败: {}", e))?;

            tx.execute_batch(
                "
                CREATE TABLE IF NOT EXISTS platforms (
                    platform_id TEXT PRIMARY KEY,
                    platform_name TEXT NOT NULL,
                    official_url TEXT NOT NULL,
                    icon TEXT NOT NULL DEFAULT '',
                    color TEXT NOT NULL DEFAULT '#205EA6',
                    category TEXT NOT NULL DEFAULT '通用助手',
                    sort_order INTEGER NOT NULL DEFAULT 0,
                    enabled INTEGER NOT NULL DEFAULT 1,
                    is_builtin INTEGER NOT NULL DEFAULT 0,
                    notes TEXT NOT NULL DEFAULT '',
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS account_groups (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL UNIQUE,
                    color TEXT NOT NULL DEFAULT '#24837B',
                    sort_order INTEGER NOT NULL DEFAULT 0,
                    created_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS tags (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL UNIQUE,
                    color TEXT NOT NULL DEFAULT '#5E409D',
                    created_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS proxy_configs (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    proxy_type TEXT NOT NULL,
                    host TEXT NOT NULL DEFAULT '',
                    port INTEGER NOT NULL DEFAULT 0,
                    username TEXT NOT NULL DEFAULT '',
                    password_encrypted TEXT NOT NULL DEFAULT '',
                    notes TEXT NOT NULL DEFAULT '',
                    last_ip TEXT NOT NULL DEFAULT '',
                    last_region TEXT NOT NULL DEFAULT '',
                    last_latency_ms INTEGER,
                    last_checked_at TEXT NOT NULL DEFAULT '',
                    sort_order INTEGER NOT NULL DEFAULT 0,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS accounts (
                    id TEXT PRIMARY KEY,
                    platform_id TEXT NOT NULL,
                    nickname TEXT NOT NULL,
                    notes TEXT NOT NULL DEFAULT '',
                    email TEXT NOT NULL DEFAULT '',
                    group_id TEXT NOT NULL DEFAULT '',
                    browser TEXT NOT NULL DEFAULT 'edge',
                    window_mode TEXT NOT NULL DEFAULT 'standard',
                    network_mode TEXT NOT NULL DEFAULT 'system',
                    proxy_config_id TEXT NOT NULL DEFAULT '',
                    custom_url TEXT NOT NULL DEFAULT '',
                    is_favorite INTEGER NOT NULL DEFAULT 0,
                    is_pinned INTEGER NOT NULL DEFAULT 0,
                    is_archived INTEGER NOT NULL DEFAULT 0,
                    sort_order INTEGER NOT NULL DEFAULT 0,
                    profile_uuid TEXT NOT NULL UNIQUE,
                    last_launched_at TEXT NOT NULL DEFAULT '',
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (platform_id) REFERENCES platforms(platform_id)
                );

                CREATE TABLE IF NOT EXISTS account_tags (
                    account_id TEXT NOT NULL,
                    tag_id TEXT NOT NULL,
                    PRIMARY KEY (account_id, tag_id),
                    FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE,
                    FOREIGN KEY (tag_id) REFERENCES tags(id) ON DELETE CASCADE
                );

                CREATE TABLE IF NOT EXISTS subscriptions (
                    id TEXT PRIMARY KEY,
                    account_id TEXT NOT NULL UNIQUE,
                    plan_type TEXT NOT NULL DEFAULT 'Free',
                    start_date TEXT NOT NULL DEFAULT '',
                    expire_date TEXT NOT NULL DEFAULT '',
                    custom_reset_time TEXT NOT NULL DEFAULT '',
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE
                );

                CREATE TABLE IF NOT EXISTS usage_records (
                    id TEXT PRIMARY KEY,
                    account_id TEXT NOT NULL,
                    quota_status TEXT NOT NULL DEFAULT 'unknown',
                    quota_text TEXT NOT NULL DEFAULT '',
                    provider_type TEXT NOT NULL DEFAULT 'local_manual_v1',
                    recorded_at TEXT NOT NULL,
                    notes TEXT NOT NULL DEFAULT '',
                    FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE
                );

                CREATE TABLE IF NOT EXISTS prompt_categories (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL UNIQUE,
                    sort_order INTEGER NOT NULL DEFAULT 0,
                    is_builtin INTEGER NOT NULL DEFAULT 0,
                    created_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS prompts (
                    id TEXT PRIMARY KEY,
                    category_id TEXT NOT NULL,
                    title TEXT NOT NULL,
                    content TEXT NOT NULL,
                    tags_json TEXT NOT NULL DEFAULT '[]',
                    is_favorite INTEGER NOT NULL DEFAULT 0,
                    sort_order INTEGER NOT NULL DEFAULT 0,
                    created_at TEXT NOT NULL,
                    updated_at TEXT NOT NULL,
                    FOREIGN KEY (category_id) REFERENCES prompt_categories(id)
                );

                CREATE TABLE IF NOT EXISTS launch_history (
                    id TEXT PRIMARY KEY,
                    account_id TEXT NOT NULL,
                    account_nickname TEXT NOT NULL,
                    platform_name TEXT NOT NULL,
                    browser TEXT NOT NULL,
                    window_mode TEXT NOT NULL,
                    network_label TEXT NOT NULL,
                    action_type TEXT NOT NULL,
                    launched_at TEXT NOT NULL
                );

                CREATE TABLE IF NOT EXISTS settings (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL,
                    updated_at TEXT NOT NULL
                );

                CREATE INDEX IF NOT EXISTS idx_accounts_platform ON accounts(platform_id);
                CREATE INDEX IF NOT EXISTS idx_accounts_archived ON accounts(is_archived);
                CREATE INDEX IF NOT EXISTS idx_usage_account ON usage_records(account_id, recorded_at DESC);
                CREATE INDEX IF NOT EXISTS idx_launch_time ON launch_history(launched_at DESC);
                ",
            )
            .map_err(|e| format!("创建 V1 12张核心表结构失败: {}", e))?;

            let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
            Self::seed_initial_data(&tx, &now)?;

            tx.execute(
                "INSERT INTO schema_migrations (version, description, applied_at) VALUES (?1, ?2, ?3)",
                params![1_i64, "V1.0 initial 12-table schema for AI Hub (Zhixia)", now],
            )
            .map_err(|e| format!("记录数据库迁移版本失败: {}", e))?;

            tx.commit().map_err(|e| format!("提交迁移事务失败: {}", e))?;
        }

        if current_ver < 2 {
            let tx = conn
                .transaction()
                .map_err(|e| format!("开启 V2 数据库迁移事务失败: {}", e))?;

            // 1. Safely extend accounts table without touching existing rows
            let mut has_launch_mode = false;
            let mut has_custom_exe = false;
            {
                let mut col_stmt = tx
                    .prepare("PRAGMA table_info(accounts)")
                    .map_err(|e| format!("检查 accounts 表结构失败: {}", e))?;
                let cols = col_stmt
                    .query_map([], |r| r.get::<_, String>(1))
                    .map_err(|e| format!("读取 accounts 列名失败: {}", e))?;
                for col in cols {
                    let name = col.unwrap_or_default();
                    if name == "launch_mode" {
                        has_launch_mode = true;
                    } else if name == "custom_exe_path" {
                        has_custom_exe = true;
                    }
                }
            }

            if !has_launch_mode {
                tx.execute(
                    "ALTER TABLE accounts ADD COLUMN launch_mode TEXT NOT NULL DEFAULT 'browser_isolated'",
                    [],
                )
                .map_err(|e| format!("添加 accounts.launch_mode 列失败: {}", e))?;
            }
            if !has_custom_exe {
                tx.execute(
                    "ALTER TABLE accounts ADD COLUMN custom_exe_path TEXT NOT NULL DEFAULT ''",
                    [],
                )
                .map_err(|e| format!("添加 accounts.custom_exe_path 列失败: {}", e))?;
            }

            // Preserve V1 launch behavior for every existing account
            tx.execute(
                "UPDATE accounts
                 SET launch_mode = CASE
                    WHEN window_mode = 'app' THEN 'browser_app'
                    ELSE 'browser_isolated'
                 END",
                [],
            )
            .map_err(|e| format!("回填已有账号默认启动方式失败: {}", e))?;

            // 2. Create desktop_clients table
            tx.execute_batch(
                "CREATE TABLE IF NOT EXISTS desktop_clients (
                    platform_id TEXT PRIMARY KEY,
                    client_name TEXT NOT NULL,
                    install_status TEXT NOT NULL DEFAULT 'not_detected',
                    launch_kind TEXT NOT NULL DEFAULT 'none',
                    exe_path TEXT NOT NULL DEFAULT '',
                    app_id TEXT NOT NULL DEFAULT '',
                    detection_source TEXT NOT NULL DEFAULT '',
                    manual_override INTEGER NOT NULL DEFAULT 0,
                    multi_instance_supported INTEGER NOT NULL DEFAULT 0,
                    last_checked_at TEXT NOT NULL DEFAULT '',
                    FOREIGN KEY (platform_id) REFERENCES platforms(platform_id) ON DELETE CASCADE
                );",
            )
            .map_err(|e| format!("创建 desktop_clients 表失败: {}", e))?;

            // 3. Upgrade built-in platforms cleanly without breaking existing foreign keys
            let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
            tx.execute(
                "UPDATE platforms SET platform_name = 'WorkBuddy 国内版', updated_at = ?1 WHERE platform_id = 'workbuddy'",
                params![now],
            )
            .map_err(|e| format!("更新 WorkBuddy 国内版名称失败: {}", e))?;

            let v2_platforms = [
                ("workbuddy_ai", "WorkBuddy AI", "https://workbuddy.ai/", "WBAI", "#205EA6", "办公协同", 13, "WorkBuddy AI 国际/独立版"),
                ("antigravity", "Antigravity", "https://antigravity.google/", "AGY", "#5E409D", "开发智能体", 14, "Google Antigravity 桌面端与网页入口"),
            ];
            for (id, name, url, icon, color, cat, order, notes) in v2_platforms {
                tx.execute(
                    "INSERT OR IGNORE INTO platforms
                     (platform_id, platform_name, official_url, icon, color, category, sort_order, enabled, is_builtin, notes, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1, 1, ?8, ?9, ?9)",
                    params![id, name, url, icon, color, cat, order, notes, now],
                )
                .map_err(|e| format!("写入 V2 新增平台失败: {}", e))?;
            }

            // 4. Optimize Mihomo Party dual-subscription proxy display names in-place (preserving ID, host, port, and account links)
            tx.execute(
                "UPDATE proxy_configs SET name = 'ChatGPT 专用线路', updated_at = ?1
                 WHERE host = '127.0.0.1' AND port = 17901 AND name LIKE '%ChatGPT%'",
                params![now],
            )
            .map_err(|e| format!("优化 ChatGPT 专用线路名称失败: {}", e))?;
            tx.execute(
                "UPDATE proxy_configs SET name = 'Gemini 专用线路', updated_at = ?1
                 WHERE host = '127.0.0.1' AND port = 17902 AND name LIKE '%Gemini%'",
                params![now],
            )
            .map_err(|e| format!("优化 Gemini 专用线路名称失败: {}", e))?;

            tx.execute(
                "INSERT INTO schema_migrations (version, description, applied_at) VALUES (?1, ?2, ?3)",
                params![2_i64, "V1.1 multi-launch modes, desktop_clients table, Antigravity/WorkBuddy AI platforms, Mihomo proxy labels", now],
            )
            .map_err(|e| format!("记录 V2 迁移版本失败: {}", e))?;

            tx.commit().map_err(|e| format!("提交 V2 迁移事务失败: {}", e))?;
        }

        Ok(())
    }

    fn seed_initial_data(conn: &Connection, now: &str) -> Result<(), String> {
        let builtin_platforms = [
            ("chatgpt", "ChatGPT", "https://chatgpt.com/", "GPT", "#66800B", "海外通用", 1, "OpenAI 官方网页入口"),
            ("gemini", "Gemini", "https://gemini.google.com/", "GEM", "#205EA6", "海外通用", 2, "Google Gemini 官方入口"),
            ("claude", "Claude", "https://claude.ai/", "CLD", "#BC5215", "海外通用", 3, "Anthropic Claude 官方入口"),
            ("muse", "Muse", "https://www.museai.cc/", "MUSE", "#A02F6F", "创作辅助", 4, "支持在账号中设置自定义启动地址"),
            ("cue", "Cue", "https://cue.ai/", "CUE", "#AD8301", "效率助手", 5, "支持在账号中设置自定义启动地址"),
            ("grok", "Grok", "https://grok.com/", "GRK", "#100F0F", "海外通用", 6, "xAI Grok 官方入口"),
            ("deepseek", "DeepSeek", "https://chat.deepseek.com/", "DS", "#205EA6", "国产大模型", 7, "深度求索官方对话入口（推荐直连）"),
            ("doubao", "豆包", "https://www.doubao.com/chat/", "豆包", "#24837B", "国产大模型", 8, "字节跳动豆包网页版（推荐直连）"),
            ("kimi", "Kimi", "https://www.kimi.com/", "KIMI", "#5E409D", "国产大模型", 9, "月之暗面 Kimi 官方入口（推荐直连）"),
            ("qianwen", "通义千问", "https://www.tongyi.com/qianwen/", "千问", "#5E409D", "国产大模型", 10, "阿里通义千问官方入口（推荐直连）"),
            ("yuanbao", "腾讯元宝", "https://yuanbao.tencent.com/", "元宝", "#24837B", "国产大模型", 11, "腾讯元宝官方入口（推荐直连）"),
            ("workbuddy", "WorkBuddy 国内版", "https://workbuddy.ai/", "WB", "#24837B", "办公协同", 12, "支持按实际部署域名自定义启动网址"),
            ("workbuddy_ai", "WorkBuddy AI", "https://workbuddy.ai/", "WBAI", "#205EA6", "办公协同", 13, "WorkBuddy AI 国际/独立版"),
            ("antigravity", "Antigravity", "https://antigravity.google/", "AGY", "#5E409D", "开发智能体", 14, "Google Antigravity 桌面端与网页入口"),
        ];

        for (id, name, url, icon, color, cat, order, notes) in builtin_platforms {
            conn.execute(
                "INSERT OR IGNORE INTO platforms
                 (platform_id, platform_name, official_url, icon, color, category, sort_order, enabled, is_builtin, notes, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1, 1, ?8, ?9, ?9)",
                params![id, name, url, icon, color, cat, order, notes, now],
            )
            .map_err(|e| format!("预置平台数据失败: {}", e))?;
        }

        let default_groups = [
            ("grp-stock", "股票投研", "#205EA6", 1),
            ("grp-media", "自媒体创作", "#24837B", 2),
            ("grp-code", "编程开发", "#5E409D", 3),
            ("grp-study", "日常学习", "#66800B", 4),
            ("grp-work", "主力工作", "#BC5215", 5),
        ];
        for (id, name, color, order) in default_groups {
            conn.execute(
                "INSERT OR IGNORE INTO account_groups (id, name, color, sort_order, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, name, color, order, now],
            )
            .map_err(|e| format!("预置分组失败: {}", e))?;
        }

        let default_proxies = [
            ("px-local-7890", "本地分流 7890", "http", "127.0.0.1", 7890, "常用本地代理主端口（无认证）", 1),
            ("px-local-7891", "独立端口 7891", "http", "127.0.0.1", 7891, "多账号分流端口 1（无认证）", 2),
            ("px-local-7892", "独立端口 7892", "socks5", "127.0.0.1", 7892, "多账号 SOCKS5 分流端口 2（无认证）", 3),
        ];
        for (id, name, ptype, host, port, notes, order) in default_proxies {
            conn.execute(
                "INSERT OR IGNORE INTO proxy_configs
                 (id, name, proxy_type, host, port, username, password_encrypted, notes, sort_order, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, '', '', ?6, ?7, ?8, ?8)",
                params![id, name, ptype, host, port, notes, order, now],
            )
            .map_err(|e| format!("预置本地分流端口配置失败: {}", e))?;
        }

        let categories = [
            ("cat-stock", "股票研究", 1),
            ("cat-chain", "产业链分析", 2),
            ("cat-media", "自媒体创作", 3),
            ("cat-image", "图像生成", 4),
            ("cat-video", "视频制作", 5),
            ("cat-english", "英语学习", 6),
            ("cat-code", "编程开发", 7),
            ("cat-daily", "日常使用", 8),
        ];
        for (id, name, order) in categories {
            conn.execute(
                "INSERT OR IGNORE INTO prompt_categories (id, name, sort_order, is_builtin, created_at)
                 VALUES (?1, ?2, ?3, 1, ?4)",
                params![id, name, order, now],
            )
            .map_err(|e| format!("预置提示词分类失败: {}", e))?;
        }

        let sample_prompts = [
            (
                "cat-stock",
                "个股预期差与证伪指标拆解",
                "请对【{{股票名称}}】围绕【{{研究主题}}】展开买方深度审视：\n1. 当前核心业务与该逻辑的真实收入/订单/产能证据等级（区分公告年报强证据 vs 传闻待验证）；\n2. 市场多头最容易高估的 3 个假设前提；\n3. 未来 1~2 个季度可跟踪的关键证伪指标。",
                "[\"投研\",\"核验\"]",
                1,
            ),
            (
                "cat-chain",
                "产业链卡脖子环节与供需梳理",
                "请系统梳理【{{研究主题}}】产业链：\n1. 上中下游核心环节、技术壁垒与价值量分布；\n2. 当前供给最紧缺或国产替代确定性最高的瓶颈节点；\n3. 对应代表性厂商及其量产/认证进展边界。",
                "[\"产业链\",\"瓶颈\"]",
                1,
            ),
            (
                "cat-media",
                "长文重构为多平台发布稿",
                "请围绕标题《{{文章标题}}》，针对【{{目标平台}}】读者阅读习惯重构核心提纲：\n1. 开头 3 秒核心反常识钩子；\n2. 3~4 个带判断句小标题的论证模块；\n3. 可直接引用的数据清单与结尾行动总结。",
                "[\"自媒体\",\"改写\"]",
                1,
            ),
            (
                "cat-code",
                "桌面与系统代码安全边界审计",
                "请以安全架构师视角审查以下【{{研究主题}}】代码：\n1. 命令注入、路径穿越与敏感凭证泄露风险；\n2. 并发锁、空值与外部网络超时异常处理；\n3. 给出最小可验证的修复补丁：\n\n",
                "[\"代码审查\",\"安全\"]",
                0,
            ),
            (
                "cat-english",
                "专业英文研报精读与地道表达提取",
                "请帮我精读以下关于【{{研究主题}}】的英文段落：\n1. 准确流畅的中文专业译文；\n2. 提炼 5 个高频商业/技术地道短语及造句；\n3. 一句话总结作者潜台词：\n\n",
                "[\"英语\",\"精读\"]",
                0,
            ),
        ];

        for (idx, (cat_id, title, content, tags_json, fav)) in sample_prompts.iter().enumerate() {
            conn.execute(
                "INSERT INTO prompts (id, category_id, title, content, tags_json, is_favorite, sort_order, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)",
                params![
                    Uuid::new_v4().to_string(),
                    cat_id,
                    title,
                    content,
                    tags_json,
                    fav,
                    (idx + 1) as i64,
                    now
                ],
            )
            .map_err(|e| format!("写入内置提示词失败: {}", e))?;
        }

        let default_settings = [
            ("theme", "system"),
            ("sidebar_collapsed", "false"),
            ("hide_empty_platforms", "false"),
            ("view_mode", "list"),
            ("close_behavior", "ask"),
            ("ip_check_url", "https://ipwho.is/?lang=zh-CN"),
            ("ip_check_service_name", "ipwho.is 公共地理信息服务"),
            ("custom_edge_path", ""),
            ("custom_chrome_path", ""),
            ("window_width", "1280"),
            ("window_height", "820"),
            ("window_maximized", "false"),
        ];

        for (k, v) in default_settings {
            conn.execute(
                "INSERT OR IGNORE INTO settings (key, value, updated_at) VALUES (?1, ?2, ?3)",
                params![k, v, now],
            )
            .map_err(|e| format!("初始化默认设置失败: {}", e))?;
        }

        Ok(())
    }

    pub fn schema_version(&self) -> Result<i64, String> {
        let conn = self.connect()?;
        conn.query_row(
            "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
            [],
            |r| r.get(0),
        )
        .map_err(|e| format!("查询 schema 版本失败: {}", e))
    }

    pub fn get_settings_map(&self) -> Result<HashMap<String, String>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare("SELECT key, value FROM settings")
            .map_err(|e| format!("读取设置失败: {}", e))?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .map_err(|e| format!("查询设置失败: {}", e))?;
        let mut map = HashMap::new();
        for item in rows {
            let (k, v) = item.map_err(|e| format!("解析设置失败: {}", e))?;
            map.insert(k, v);
        }
        Ok(map)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), String> {
        let conn = self.connect()?;
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        conn.execute(
            "INSERT INTO settings (key, value, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            params![key, value, now],
        )
        .map_err(|e| format!("保存设置 `{}` 失败: {}", key, e))?;
        Ok(())
    }

    pub fn list_platforms(&self) -> Result<Vec<PlatformDto>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT platform_id, platform_name, official_url, icon, color, category,
                        sort_order, enabled, is_builtin, notes
                 FROM platforms
                 ORDER BY sort_order ASC, created_at ASC",
            )
            .map_err(|e| format!("查询平台列表失败: {}", e))?;
        let rows = stmt
            .query_map([], |r| {
                Ok(PlatformDto {
                    platform_id: r.get(0)?,
                    platform_name: r.get(1)?,
                    official_url: r.get(2)?,
                    icon: r.get(3)?,
                    color: r.get(4)?,
                    category: r.get(5)?,
                    sort_order: r.get(6)?,
                    enabled: r.get::<_, i64>(7)? != 0,
                    is_builtin: r.get::<_, i64>(8)? != 0,
                    notes: r.get(9)?,
                })
            })
            .map_err(|e| format!("读取平台数据失败: {}", e))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|e| format!("解析平台记录失败: {}", e))?);
        }
        Ok(out)
    }

    pub fn upsert_platform(&self, input: PlatformInput) -> Result<Vec<PlatformDto>, String> {
        let name = input.platform_name.trim();
        if name.is_empty() {
            return Err("平台名称不能为空".to_string());
        }
        let clean_url = validate_http_url(&input.official_url, true)?;
        let icon = if input.icon.trim().is_empty() {
            name.chars().take(3).collect::<String>().to_uppercase()
        } else {
            input.icon.trim().to_string()
        };
        let color = if input.color.trim().is_empty() {
            "#205EA6".to_string()
        } else {
            input.color.trim().to_string()
        };

        let conn = self.connect()?;
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let enabled_i = if input.enabled { 1 } else { 0 };

        match input.platform_id.filter(|s| !s.trim().is_empty()) {
            Some(pid) => {
                let order = input.sort_order.unwrap_or(99);
                conn.execute(
                    "UPDATE platforms
                     SET platform_name = ?1, official_url = ?2, icon = ?3, color = ?4,
                         category = ?5, sort_order = ?6, enabled = ?7, notes = ?8, updated_at = ?9
                     WHERE platform_id = ?10",
                    params![
                        name,
                        clean_url,
                        icon,
                        color,
                        input.category.trim(),
                        order,
                        enabled_i,
                        input.notes.trim(),
                        now,
                        pid
                    ],
                )
                .map_err(|e| format!("更新平台失败: {}", e))?;
            }
            None => {
                let new_id = format!("custom-{}", Uuid::new_v4().simple());
                let max_order: i64 = conn
                    .query_row("SELECT COALESCE(MAX(sort_order), 0) FROM platforms", [], |r| {
                        r.get(0)
                    })
                    .unwrap_or(20);
                conn.execute(
                    "INSERT INTO platforms
                     (platform_id, platform_name, official_url, icon, color, category, sort_order, enabled, is_builtin, notes, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0, ?9, ?10, ?10)",
                    params![
                        new_id,
                        name,
                        clean_url,
                        icon,
                        color,
                        if input.category.trim().is_empty() { "自定义平台" } else { input.category.trim() },
                        input.sort_order.unwrap_or(max_order + 1),
                        enabled_i,
                        input.notes.trim(),
                        now
                    ],
                )
                .map_err(|e| format!("添加自定义平台失败: {}", e))?;
            }
        }

        self.list_platforms()
    }

    pub fn delete_custom_platform(&self, platform_id: &str) -> Result<Vec<PlatformDto>, String> {
        let conn = self.connect()?;
        let is_builtin: i64 = conn
            .query_row(
                "SELECT is_builtin FROM platforms WHERE platform_id = ?1",
                params![platform_id],
                |r| r.get(0),
            )
            .optional()
            .map_err(|e| format!("查询平台失败: {}", e))?
            .ok_or_else(|| "未找到该平台".to_string())?;
        if is_builtin != 0 {
            return Err("内置平台不可直接删除，可在平台管理中将其设为禁用隐藏".to_string());
        }
        let used_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM accounts WHERE platform_id = ?1",
                params![platform_id],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if used_count > 0 {
            return Err(format!("该平台下仍有 {} 个关联账号，请先迁移或删除对应账号", used_count));
        }
        conn.execute("DELETE FROM platforms WHERE platform_id = ?1", params![platform_id])
            .map_err(|e| format!("删除自定义平台失败: {}", e))?;
        self.list_platforms()
    }

    pub fn list_groups(&self) -> Result<Vec<GroupDto>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare("SELECT id, name, color, sort_order FROM account_groups ORDER BY sort_order ASC, name ASC")
            .map_err(|e| format!("查询分组失败: {}", e))?;
        let rows = stmt
            .query_map([], |r| {
                Ok(GroupDto {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    color: r.get(2)?,
                    sort_order: r.get(3)?,
                })
            })
            .map_err(|e| format!("读取分组失败: {}", e))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|e| format!("解析分组失败: {}", e))?);
        }
        Ok(out)
    }

    pub fn create_group(&self, name: &str, color: &str) -> Result<Vec<GroupDto>, String> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err("分组名称不能为空".to_string());
        }
        let conn = self.connect()?;
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let max_order: i64 = conn
            .query_row("SELECT COALESCE(MAX(sort_order), 0) FROM account_groups", [], |r| {
                r.get(0)
            })
            .unwrap_or(0);
        conn.execute(
            "INSERT OR IGNORE INTO account_groups (id, name, color, sort_order, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                format!("grp-{}", Uuid::new_v4().simple()),
                trimmed,
                if color.trim().is_empty() { "#24837B" } else { color.trim() },
                max_order + 1,
                now
            ],
        )
        .map_err(|e| format!("新建分组失败: {}", e))?;
        self.list_groups()
    }

    pub fn list_tags(&self) -> Result<Vec<TagDto>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare("SELECT id, name, color FROM tags ORDER BY name ASC")
            .map_err(|e| format!("查询标签失败: {}", e))?;
        let rows = stmt
            .query_map([], |r| {
                Ok(TagDto {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    color: r.get(2)?,
                })
            })
            .map_err(|e| format!("读取标签失败: {}", e))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|e| format!("解析标签失败: {}", e))?);
        }
        Ok(out)
    }

    pub fn list_proxies(&self) -> Result<Vec<ProxyConfigDto>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, proxy_type, host, port, username, password_encrypted,
                        notes, last_ip, last_region, last_latency_ms, last_checked_at, sort_order
                 FROM proxy_configs
                 ORDER BY sort_order ASC, created_at ASC",
            )
            .map_err(|e| format!("查询网络配置失败: {}", e))?;
        let rows = stmt
            .query_map([], |r| {
                let username: String = r.get(5)?;
                let pwd_enc: String = r.get(6)?;
                let has_pwd = !pwd_enc.trim().is_empty();
                let auth_unsupported = !username.trim().is_empty() || has_pwd;
                Ok(ProxyConfigDto {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    proxy_type: r.get(2)?,
                    host: r.get(3)?,
                    port: r.get::<_, i64>(4)?.clamp(0, 65535) as u16,
                    username,
                    has_password: has_pwd,
                    browser_auth_unsupported: auth_unsupported,
                    notes: r.get(7)?,
                    last_ip: r.get(8)?,
                    last_region: r.get(9)?,
                    last_latency_ms: r.get(10)?,
                    last_checked_at: r.get(11)?,
                    sort_order: r.get(12)?,
                })
            })
            .map_err(|e| format!("读取网络配置失败: {}", e))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|e| format!("解析网络配置失败: {}", e))?);
        }
        Ok(out)
    }

    /// Internal lookup including decrypted password (strictly kept in Rust memory for connectivity check; never logged or put in CLI args).
    pub fn get_proxy_secret_tuple(
        &self,
        proxy_id: &str,
    ) -> Result<(ProxyConfigDto, String), String> {
        let conn = self.connect()?;
        conn.query_row(
            "SELECT id, name, proxy_type, host, port, username, password_encrypted,
                    notes, last_ip, last_region, last_latency_ms, last_checked_at, sort_order
             FROM proxy_configs WHERE id = ?1",
            params![proxy_id],
            |r| {
                let username: String = r.get(5)?;
                let pwd_enc: String = r.get(6)?;
                let has_pwd = !pwd_enc.trim().is_empty();
                let dto = ProxyConfigDto {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    proxy_type: r.get(2)?,
                    host: r.get(3)?,
                    port: r.get::<_, i64>(4)?.clamp(0, 65535) as u16,
                    username: username.clone(),
                    has_password: has_pwd,
                    browser_auth_unsupported: !username.trim().is_empty() || has_pwd,
                    notes: r.get(7)?,
                    last_ip: r.get(8)?,
                    last_region: r.get(9)?,
                    last_latency_ms: r.get(10)?,
                    last_checked_at: r.get(11)?,
                    sort_order: r.get(12)?,
                };
                Ok((dto, pwd_enc))
            },
        )
        .map_err(|e| format!("未找到指定代理配置: {}", e))
        .and_then(|(dto, pwd_enc)| {
            let plain = dpapi_decrypt(&pwd_enc)?;
            Ok((dto, plain))
        })
    }

    pub fn upsert_proxy(&self, input: ProxyConfigInput) -> Result<Vec<ProxyConfigDto>, String> {
        let name = input.name.trim();
        if name.is_empty() {
            return Err("网络配置名称不能为空".to_string());
        }
        let ptype = input.proxy_type.trim().to_ascii_lowercase();
        if !["direct", "http", "https", "socks5"].contains(&ptype.as_str()) {
            return Err("不支持的代理协议类型".to_string());
        }
        if ptype != "direct" {
            if input.host.trim().is_empty() {
                return Err("代理主机地址不能为空（如 127.0.0.1）".to_string());
            }
            if input.port == 0 {
                return Err("代理端口必须在 1 ~ 65535 之间".to_string());
            }
        }

        let conn = self.connect()?;
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

        match input.id.filter(|s| !s.trim().is_empty()) {
            Some(existing_id) => {
                let pwd_enc = if input.keep_existing_password && input.password.is_empty() {
                    conn.query_row(
                        "SELECT password_encrypted FROM proxy_configs WHERE id = ?1",
                        params![existing_id],
                        |r| r.get::<_, String>(0),
                    )
                    .unwrap_or_default()
                } else {
                    dpapi_encrypt(&input.password)?
                };

                conn.execute(
                    "UPDATE proxy_configs
                     SET name = ?1, proxy_type = ?2, host = ?3, port = ?4,
                         username = ?5, password_encrypted = ?6, notes = ?7, updated_at = ?8
                     WHERE id = ?9",
                    params![
                        name,
                        ptype,
                        input.host.trim(),
                        input.port as i64,
                        input.username.trim(),
                        pwd_enc,
                        input.notes.trim(),
                        now,
                        existing_id
                    ],
                )
                .map_err(|e| format!("更新网络配置失败: {}", e))?;
            }
            None => {
                let pwd_enc = dpapi_encrypt(&input.password)?;
                let max_order: i64 = conn
                    .query_row("SELECT COALESCE(MAX(sort_order), 0) FROM proxy_configs", [], |r| {
                        r.get(0)
                    })
                    .unwrap_or(0);
                conn.execute(
                    "INSERT INTO proxy_configs
                     (id, name, proxy_type, host, port, username, password_encrypted, notes, sort_order, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10)",
                    params![
                        format!("px-{}", Uuid::new_v4().simple()),
                        name,
                        ptype,
                        input.host.trim(),
                        input.port as i64,
                        input.username.trim(),
                        pwd_enc,
                        input.notes.trim(),
                        max_order + 1,
                        now
                    ],
                )
                .map_err(|e| format!("新建网络配置失败: {}", e))?;
            }
        }

        self.list_proxies()
    }

    pub fn delete_proxy(&self, id: &str) -> Result<Vec<ProxyConfigDto>, String> {
        let conn = self.connect()?;
        // Detach accounts referencing this deleted proxy back to `system` safely
        conn.execute(
            "UPDATE accounts SET network_mode = 'system', proxy_config_id = '' WHERE proxy_config_id = ?1",
            params![id],
        )
        .map_err(|e| format!("解绑关联账号代理失败: {}", e))?;
        conn.execute("DELETE FROM proxy_configs WHERE id = ?1", params![id])
            .map_err(|e| format!("删除代理配置失败: {}", e))?;
        self.list_proxies()
    }

    pub fn update_proxy_test_result(
        &self,
        proxy_id: &str,
        ip: &str,
        region: &str,
        latency_ms: u64,
    ) -> Result<(), String> {
        let conn = self.connect()?;
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        conn.execute(
            "UPDATE proxy_configs
             SET last_ip = ?1, last_region = ?2, last_latency_ms = ?3, last_checked_at = ?4
             WHERE id = ?5",
            params![ip, region, latency_ms as i64, now, proxy_id],
        )
        .map_err(|e| format!("保存代理检测结果失败: {}", e))?;
        Ok(())
    }

    pub fn list_accounts(&self) -> Result<Vec<AccountDto>, String> {
        let conn = self.connect()?;
        let platforms: HashMap<String, PlatformDto> = self
            .list_platforms()?
            .into_iter()
            .map(|p| (p.platform_id.clone(), p))
            .collect();
        let groups: HashMap<String, GroupDto> = self
            .list_groups()?
            .into_iter()
            .map(|g| (g.id.clone(), g))
            .collect();
        let proxies: HashMap<String, ProxyConfigDto> = self
            .list_proxies()?
            .into_iter()
            .map(|p| (p.id.clone(), p))
            .collect();

        // Load account_tags join map
        let mut tag_map: HashMap<String, Vec<TagDto>> = HashMap::new();
        {
            let mut t_stmt = conn
                .prepare(
                    "SELECT at.account_id, t.id, t.name, t.color
                     FROM account_tags at
                     JOIN tags t ON t.id = at.tag_id
                     ORDER BY t.name ASC",
                )
                .map_err(|e| format!("查询账号标签失败: {}", e))?;
            let t_rows = t_stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        TagDto {
                            id: r.get(1)?,
                            name: r.get(2)?,
                            color: r.get(3)?,
                        },
                    ))
                })
                .map_err(|e| format!("读取账号标签失败: {}", e))?;
            for item in t_rows {
                let (acc_id, tag) = item.map_err(|e| format!("解析标签关联失败: {}", e))?;
                tag_map.entry(acc_id).or_default().push(tag);
            }
        }

        // Load subscriptions
        let mut sub_map: HashMap<String, SubscriptionDto> = HashMap::new();
        {
            let mut s_stmt = conn
                .prepare(
                    "SELECT account_id, plan_type, start_date, expire_date, custom_reset_time
                     FROM subscriptions",
                )
                .map_err(|e| format!("查询订阅表失败: {}", e))?;
            let s_rows = s_stmt
                .query_map([], |r| {
                    let acc_id: String = r.get(0)?;
                    let expire: String = r.get(3)?;
                    let days = calc_days_remaining(&expire);
                    Ok((
                        acc_id,
                        SubscriptionDto {
                            plan_type: r.get(1)?,
                            start_date: r.get(2)?,
                            expire_date: expire,
                            custom_reset_time: r.get(4)?,
                            days_remaining: days,
                        },
                    ))
                })
                .map_err(|e| format!("读取订阅失败: {}", e))?;
            for item in s_rows {
                let (acc_id, sub) = item.map_err(|e| format!("解析订阅失败: {}", e))?;
                sub_map.insert(acc_id, sub);
            }
        }

        // Load latest usage record per account
        let mut usage_map: HashMap<String, ManualUsageRecord> = HashMap::new();
        {
            let mut u_stmt = conn
                .prepare(
                    "SELECT account_id, quota_status, quota_text, recorded_at, notes
                     FROM usage_records
                     ORDER BY recorded_at ASC",
                )
                .map_err(|e| format!("查询额度记录失败: {}", e))?;
            let u_rows = u_stmt
                .query_map([], |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        ManualUsageRecord {
                            quota_status: r.get(1)?,
                            quota_text: r.get(2)?,
                            recorded_at: r.get(3)?,
                            notes: r.get(4)?,
                        },
                    ))
                })
                .map_err(|e| format!("读取额度记录失败: {}", e))?;
            for item in u_rows {
                let (acc_id, rec) = item.map_err(|e| format!("解析额度失败: {}", e))?;
                usage_map.insert(acc_id, rec);
            }
        }

        let usage_provider = LocalHonestUsageProvider;
        let mut stmt = conn
            .prepare(
                "SELECT id, platform_id, nickname, notes, email, group_id,
                        browser, window_mode, network_mode, proxy_config_id, custom_url,
                        is_favorite, is_pinned, is_archived, sort_order, profile_uuid,
                        last_launched_at, created_at, launch_mode, custom_exe_path
                 FROM accounts
                 ORDER BY sort_order ASC, created_at ASC",
            )
            .map_err(|e| format!("查询账号表失败: {}", e))?;

        let rows = stmt
            .query_map([], |r| {
                let id: String = r.get(0)?;
                let platform_id: String = r.get(1)?;
                let group_id: String = r.get(5)?;
                let network_mode: String = r.get(8)?;
                let proxy_config_id: String = r.get(9)?;
                let custom_url: String = r.get(10)?;

                let plat = platforms.get(&platform_id);
                let platform_name = plat
                    .map(|p| p.platform_name.clone())
                    .unwrap_or_else(|| platform_id.clone());
                let platform_icon = plat
                    .map(|p| p.icon.clone())
                    .unwrap_or_else(|| "AI".to_string());
                let platform_color = plat
                    .map(|p| p.color.clone())
                    .unwrap_or_else(|| "#205EA6".to_string());
                let official_url = plat
                    .map(|p| p.official_url.clone())
                    .unwrap_or_else(|| "https://chatgpt.com/".to_string());

                let effective_url = if custom_url.trim().is_empty() {
                    official_url
                } else {
                    custom_url.clone()
                };

                let group_name = groups
                    .get(&group_id)
                    .map(|g| g.name.clone())
                    .unwrap_or_default();

                let (network_label, proxy_auth_unsupported) = match network_mode.as_str() {
                    "direct" => ("直连".to_string(), false),
                    "proxy" => {
                        if let Some(px) = proxies.get(&proxy_config_id) {
                            (px.name.clone(), px.browser_auth_unsupported)
                        } else {
                            ("系统默认".to_string(), false)
                        }
                    }
                    _ => ("系统默认".to_string(), false),
                };

                let subscription = sub_map.get(&id).cloned().unwrap_or(SubscriptionDto {
                    plan_type: "Free".to_string(),
                    start_date: String::new(),
                    expire_date: String::new(),
                    custom_reset_time: String::new(),
                    days_remaining: None,
                });

                let usage = usage_provider.resolve_usage(&platform_id, usage_map.get(&id));

                Ok(AccountDto {
                    id: id.clone(),
                    platform_id,
                    platform_name,
                    platform_icon,
                    platform_color,
                    nickname: r.get(2)?,
                    notes: r.get(3)?,
                    email: r.get(4)?,
                    group_id,
                    group_name,
                    tags: tag_map.get(&id).cloned().unwrap_or_default(),
                    launch_mode: r.get(18)?,
                    custom_exe_path: r.get(19)?,
                    browser: r.get(6)?,
                    window_mode: r.get(7)?,
                    network_mode,
                    proxy_config_id,
                    network_label,
                    proxy_auth_unsupported,
                    custom_url,
                    effective_url,
                    is_favorite: r.get::<_, i64>(11)? != 0,
                    is_pinned: r.get::<_, i64>(12)? != 0,
                    is_archived: r.get::<_, i64>(13)? != 0,
                    sort_order: r.get(14)?,
                    profile_uuid: r.get(15)?,
                    subscription,
                    usage,
                    last_launched_at: r.get(16)?,
                    created_at: r.get(17)?,
                })
            })
            .map_err(|e| format!("读取账号列表失败: {}", e))?;

        let mut list = Vec::new();
        for item in rows {
            list.push(item.map_err(|e| format!("解析账号记录失败: {}", e))?);
        }
        Ok(list)
    }

    pub fn get_account(&self, id: &str) -> Result<AccountDto, String> {
        self.list_accounts()?
            .into_iter()
            .find(|a| a.id == id)
            .ok_or_else(|| format!("未找到账号 ID: {}", id))
    }

    pub fn upsert_account(&self, input: AccountInput) -> Result<AccountDto, String> {
        let nickname = input.nickname.trim();
        if nickname.is_empty() {
            return Err("账号昵称不能为空".to_string());
        }
        let clean_custom_url = if input.custom_url.trim().is_empty() {
            String::new()
        } else {
            validate_http_url(&input.custom_url, true)?
        };
        let normalized_launch_mode = match input.launch_mode.trim() {
            "desktop_client" | "browser_isolated" | "browser_app" | "default_browser" | "custom_exe" => {
                input.launch_mode.trim().to_string()
            }
            _ => {
                if input.window_mode == "app" {
                    "browser_app".to_string()
                } else {
                    "browser_isolated".to_string()
                }
            }
        };
        let clean_custom_exe = if input.custom_exe_path.trim().is_empty() {
            String::new()
        } else {
            validate_local_application_exe(&input.custom_exe_path)?
                .to_string_lossy()
                .into_owned()
        };
        let synced_window_mode = if normalized_launch_mode == "browser_app" {
            "app".to_string()
        } else if normalized_launch_mode == "browser_isolated" {
            "standard".to_string()
        } else {
            input.window_mode.trim().to_string()
        };

        let mut conn = self.connect()?;
        let tx = conn
            .transaction()
            .map_err(|e| format!("开启账号保存事务失败: {}", e))?;
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

        let (account_id, profile_uuid) = match input.id.filter(|s| !s.trim().is_empty()) {
            Some(existing_id) => {
                let p_uuid: String = tx
                    .query_row(
                        "SELECT profile_uuid FROM accounts WHERE id = ?1",
                        params![existing_id],
                        |r| r.get(0),
                    )
                    .map_err(|_| "未找到要编辑的账号记录".to_string())?;

                tx.execute(
                    "UPDATE accounts SET
                        platform_id = ?1, nickname = ?2, notes = ?3, email = ?4,
                        group_id = ?5, browser = ?6, window_mode = ?7,
                        launch_mode = ?8, custom_exe_path = ?9,
                        network_mode = ?10, proxy_config_id = ?11, custom_url = ?12,
                        is_favorite = ?13, is_pinned = ?14, updated_at = ?15
                     WHERE id = ?16",
                    params![
                        input.platform_id.trim(),
                        nickname,
                        input.notes.trim(),
                        input.email.trim(),
                        input.group_id.trim(),
                        input.browser.trim(),
                        synced_window_mode,
                        normalized_launch_mode,
                        clean_custom_exe,
                        input.network_mode.trim(),
                        input.proxy_config_id.trim(),
                        clean_custom_url,
                        if input.is_favorite { 1 } else { 0 },
                        if input.is_pinned { 1 } else { 0 },
                        now,
                        existing_id
                    ],
                )
                .map_err(|e| format!("更新账号失败: {}", e))?;
                (existing_id, p_uuid)
            }
            None => {
                let new_id = Uuid::new_v4().to_string();
                let new_profile_uuid = Uuid::new_v4().to_string();
                let max_order: i64 = tx
                    .query_row("SELECT COALESCE(MAX(sort_order), 0) FROM accounts", [], |r| {
                        r.get(0)
                    })
                    .unwrap_or(0);

                tx.execute(
                    "INSERT INTO accounts (
                        id, platform_id, nickname, notes, email, group_id,
                        browser, window_mode, launch_mode, custom_exe_path,
                        network_mode, proxy_config_id, custom_url,
                        is_favorite, is_pinned, is_archived, sort_order, profile_uuid,
                        last_launched_at, created_at, updated_at
                    ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, 0, ?16, ?17, '', ?18, ?18)",
                    params![
                        new_id,
                        input.platform_id.trim(),
                        nickname,
                        input.notes.trim(),
                        input.email.trim(),
                        input.group_id.trim(),
                        input.browser.trim(),
                        synced_window_mode,
                        normalized_launch_mode,
                        clean_custom_exe,
                        input.network_mode.trim(),
                        input.proxy_config_id.trim(),
                        clean_custom_url,
                        if input.is_favorite { 1 } else { 0 },
                        if input.is_pinned { 1 } else { 0 },
                        max_order + 1,
                        new_profile_uuid,
                        now
                    ],
                )
                .map_err(|e| format!("创建账号记录失败: {}", e))?;
                (new_id, new_profile_uuid)
            }
        };

        // Upsert subscription row
        tx.execute(
            "INSERT INTO subscriptions (id, account_id, plan_type, start_date, expire_date, custom_reset_time, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(account_id) DO UPDATE SET
                plan_type = excluded.plan_type,
                start_date = excluded.start_date,
                expire_date = excluded.expire_date,
                custom_reset_time = excluded.custom_reset_time,
                updated_at = excluded.updated_at",
            params![
                Uuid::new_v4().to_string(),
                account_id,
                if input.plan_type.trim().is_empty() { "Free" } else { input.plan_type.trim() },
                input.start_date.trim(),
                input.expire_date.trim(),
                input.custom_reset_time.trim(),
                now
            ],
        )
        .map_err(|e| format!("保存订阅信息失败: {}", e))?;

        // Save latest manual usage record
        tx.execute(
            "INSERT INTO usage_records (id, account_id, quota_status, quota_text, provider_type, recorded_at, notes)
             VALUES (?1, ?2, ?3, ?4, 'local_manual_v1', ?5, '')",
            params![
                Uuid::new_v4().to_string(),
                account_id,
                if input.quota_status.trim().is_empty() { "unknown" } else { input.quota_status.trim() },
                input.quota_text.trim(),
                now
            ],
        )
        .map_err(|e| format!("保存额度记录失败: {}", e))?;

        // Sync tags
        tx.execute(
            "DELETE FROM account_tags WHERE account_id = ?1",
            params![account_id],
        )
        .map_err(|e| format!("清理旧标签关联失败: {}", e))?;

        for raw_tag in &input.tag_names {
            let t_name = raw_tag.trim();
            if t_name.is_empty() {
                continue;
            }
            tx.execute(
                "INSERT OR IGNORE INTO tags (id, name, color, created_at) VALUES (?1, ?2, '#5E409D', ?3)",
                params![format!("tag-{}", Uuid::new_v4().simple()), t_name, now],
            )
            .map_err(|e| format!("写入标签失败: {}", e))?;

            let tag_id: String = tx
                .query_row("SELECT id FROM tags WHERE name = ?1", params![t_name], |r| {
                    r.get(0)
                })
                .map_err(|e| format!("读取标签 ID 失败: {}", e))?;

            tx.execute(
                "INSERT OR IGNORE INTO account_tags (account_id, tag_id) VALUES (?1, ?2)",
                params![account_id, tag_id],
            )
            .map_err(|e| format!("关联账号标签失败: {}", e))?;
        }

        tx.commit().map_err(|e| format!("提交账号事务失败: {}", e))?;

        // Ensure isolated profile directory exists immediately on creation
        let valid_uuid = validate_profile_uuid(&profile_uuid)?;
        let profile_dir = self.data_root.join("profiles").join(valid_uuid);
        fs::create_dir_all(&profile_dir)
            .map_err(|e| format!("创建账号专属浏览器目录失败: {}", e))?;

        self.get_account(&account_id)
    }

    pub fn set_account_favorite(&self, id: &str, fav: bool) -> Result<(), String> {
        let conn = self.connect()?;
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        conn.execute(
            "UPDATE accounts SET is_favorite = ?1, updated_at = ?2 WHERE id = ?3",
            params![if fav { 1 } else { 0 }, now, id],
        )
        .map_err(|e| format!("更新收藏状态失败: {}", e))?;
        Ok(())
    }

    pub fn set_account_pinned(&self, id: &str, pinned: bool) -> Result<(), String> {
        let conn = self.connect()?;
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        conn.execute(
            "UPDATE accounts SET is_pinned = ?1, updated_at = ?2 WHERE id = ?3",
            params![if pinned { 1 } else { 0 }, now, id],
        )
        .map_err(|e| format!("更新工作台固定状态失败: {}", e))?;
        Ok(())
    }

    pub fn set_accounts_archived(&self, ids: &[String], archived: bool) -> Result<(), String> {
        let mut conn = self.connect()?;
        let tx = conn
            .transaction()
            .map_err(|e| format!("开启批量归档事务失败: {}", e))?;
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let flag = if archived { 1 } else { 0 };
        for id in ids {
            tx.execute(
                "UPDATE accounts SET is_archived = ?1, updated_at = ?2 WHERE id = ?3",
                params![flag, now, id],
            )
            .map_err(|e| format!("更新归档状态失败: {}", e))?;
        }
        tx.commit().map_err(|e| format!("提交归档事务失败: {}", e))
    }

    pub fn update_account_network(
        &self,
        id: &str,
        network_mode: &str,
        proxy_config_id: &str,
    ) -> Result<AccountDto, String> {
        let conn = self.connect()?;
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        conn.execute(
            "UPDATE accounts SET network_mode = ?1, proxy_config_id = ?2, updated_at = ?3 WHERE id = ?4",
            params![network_mode.trim(), proxy_config_id.trim(), now, id],
        )
        .map_err(|e| format!("修改账号网络配置失败: {}", e))?;
        self.get_account(id)
    }

    pub fn update_account_launch_mode(
        &self,
        id: &str,
        launch_mode: &str,
        custom_exe_path: Option<&str>,
    ) -> Result<AccountDto, String> {
        let mode = match launch_mode.trim() {
            "desktop_client" | "browser_isolated" | "browser_app" | "default_browser" | "custom_exe" => {
                launch_mode.trim()
            }
            other => return Err(format!("不支持的启动方式: {}", other)),
        };

        let conn = self.connect()?;
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

        if let Some(exe) = custom_exe_path {
            let clean_exe = if exe.trim().is_empty() {
                String::new()
            } else {
                validate_local_application_exe(exe)?
                    .to_string_lossy()
                    .into_owned()
            };
            conn.execute(
                "UPDATE accounts
                 SET launch_mode = ?1,
                     custom_exe_path = ?2,
                     window_mode = CASE WHEN ?1 = 'browser_app' THEN 'app' WHEN ?1 = 'browser_isolated' THEN 'standard' ELSE window_mode END,
                     updated_at = ?3
                 WHERE id = ?4",
                params![mode, clean_exe, now, id],
            )
            .map_err(|e| format!("更新账号默认启动方式失败: {}", e))?;
        } else {
            conn.execute(
                "UPDATE accounts
                 SET launch_mode = ?1,
                     window_mode = CASE WHEN ?1 = 'browser_app' THEN 'app' WHEN ?1 = 'browser_isolated' THEN 'standard' ELSE window_mode END,
                     updated_at = ?2
                 WHERE id = ?3",
                params![mode, now, id],
            )
            .map_err(|e| format!("更新账号默认启动方式失败: {}", e))?;
        }
        self.get_account(id)
    }

    pub fn list_desktop_clients(&self) -> Result<Vec<DesktopClientDto>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT platform_id, client_name, install_status, launch_kind, exe_path, app_id,
                        detection_source, manual_override, multi_instance_supported, last_checked_at
                 FROM desktop_clients
                 ORDER BY platform_id ASC",
            )
            .map_err(|e| format!("查询桌面客户端表失败: {}", e))?;
        let rows = stmt
            .query_map([], |r| {
                Ok(DesktopClientDto {
                    platform_id: r.get(0)?,
                    client_name: r.get(1)?,
                    install_status: r.get(2)?,
                    launch_kind: r.get(3)?,
                    exe_path: r.get(4)?,
                    app_id: r.get(5)?,
                    detection_source: r.get(6)?,
                    manual_override: r.get::<_, i64>(7)? != 0,
                    multi_instance_supported: r.get::<_, i64>(8)? != 0,
                    is_running: false,
                    last_checked_at: r.get(9)?,
                })
            })
            .map_err(|e| format!("读取桌面客户端记录失败: {}", e))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|e| format!("解析桌面客户端记录失败: {}", e))?);
        }
        Ok(out)
    }

    pub fn upsert_desktop_client(&self, dto: &DesktopClientDto) -> Result<(), String> {
        let conn = self.connect()?;
        conn.execute(
            "INSERT INTO desktop_clients (
                platform_id, client_name, install_status, launch_kind, exe_path, app_id,
                detection_source, manual_override, multi_instance_supported, last_checked_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
             ON CONFLICT(platform_id) DO UPDATE SET
                client_name = excluded.client_name,
                install_status = excluded.install_status,
                launch_kind = excluded.launch_kind,
                exe_path = excluded.exe_path,
                app_id = excluded.app_id,
                detection_source = excluded.detection_source,
                manual_override = excluded.manual_override,
                multi_instance_supported = excluded.multi_instance_supported,
                last_checked_at = excluded.last_checked_at",
            params![
                dto.platform_id,
                dto.client_name,
                dto.install_status,
                dto.launch_kind,
                dto.exe_path,
                dto.app_id,
                dto.detection_source,
                if dto.manual_override { 1 } else { 0 },
                if dto.multi_instance_supported { 1 } else { 0 },
                dto.last_checked_at
            ],
        )
        .map_err(|e| format!("保存桌面客户端关联失败: {}", e))?;
        Ok(())
    }

    pub fn reorder_accounts(&self, ordered_ids: &[String]) -> Result<(), String> {
        let mut conn = self.connect()?;
        let tx = conn
            .transaction()
            .map_err(|e| format!("开启排序事务失败: {}", e))?;
        for (idx, id) in ordered_ids.iter().enumerate() {
            tx.execute(
                "UPDATE accounts SET sort_order = ?1 WHERE id = ?2",
                params![(idx + 1) as i64, id],
            )
            .map_err(|e| format!("更新账号顺序失败: {}", e))?;
        }
        tx.commit().map_err(|e| format!("提交排序事务失败: {}", e))
    }

    pub fn delete_account(&self, id: &str) -> Result<String, String> {
        let conn = self.connect()?;
        let profile_uuid: String = conn
            .query_row(
                "SELECT profile_uuid FROM accounts WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .map_err(|_| "未找到要删除的账号记录".to_string())?;
        conn.execute("DELETE FROM accounts WHERE id = ?1", params![id])
            .map_err(|e| format!("删除账号管理记录失败: {}", e))?;
        Ok(profile_uuid)
    }

    pub fn record_launch_event(
        &self,
        acc: &AccountDto,
        action_type: &str,
    ) -> Result<String, String> {
        let conn = self.connect()?;
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        conn.execute(
            "UPDATE accounts SET last_launched_at = ?1 WHERE id = ?2",
            params![now, acc.id],
        )
        .map_err(|e| format!("更新最后使用时间失败: {}", e))?;
        conn.execute(
            "INSERT INTO launch_history
             (id, account_id, account_nickname, platform_name, browser, window_mode, network_label, action_type, launched_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                Uuid::new_v4().to_string(),
                acc.id,
                acc.nickname,
                acc.platform_name,
                acc.browser,
                acc.window_mode,
                acc.network_label,
                action_type,
                now
            ],
        )
        .map_err(|e| format!("写入启动历史记录失败: {}", e))?;
        Ok(now)
    }

    pub fn list_launch_history(&self, limit: usize) -> Result<Vec<LaunchHistoryDto>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, account_id, account_nickname, platform_name, browser, window_mode, network_label, action_type, launched_at
                 FROM launch_history
                 ORDER BY launched_at DESC
                 LIMIT ?1",
            )
            .map_err(|e| format!("查询启动记录失败: {}", e))?;
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                Ok(LaunchHistoryDto {
                    id: r.get(0)?,
                    account_id: r.get(1)?,
                    account_nickname: r.get(2)?,
                    platform_name: r.get(3)?,
                    browser: r.get(4)?,
                    window_mode: r.get(5)?,
                    network_label: r.get(6)?,
                    action_type: r.get(7)?,
                    launched_at: r.get(8)?,
                })
            })
            .map_err(|e| format!("读取启动记录失败: {}", e))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|e| format!("解析启动记录失败: {}", e))?);
        }
        Ok(out)
    }

    pub fn list_prompt_categories(&self) -> Result<Vec<PromptCategoryDto>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT id, name, sort_order, is_builtin
                 FROM prompt_categories
                 ORDER BY sort_order ASC, name ASC",
            )
            .map_err(|e| format!("查询提示词分类失败: {}", e))?;
        let rows = stmt
            .query_map([], |r| {
                Ok(PromptCategoryDto {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    sort_order: r.get(2)?,
                    is_builtin: r.get::<_, i64>(3)? != 0,
                })
            })
            .map_err(|e| format!("读取提示词分类失败: {}", e))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|e| format!("解析提示词分类失败: {}", e))?);
        }
        Ok(out)
    }

    pub fn create_prompt_category(&self, name: &str) -> Result<Vec<PromptCategoryDto>, String> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err("分类名称不能为空".to_string());
        }
        let conn = self.connect()?;
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let max_order: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(sort_order), 0) FROM prompt_categories",
                [],
                |r| r.get(0),
            )
            .unwrap_or(10);
        conn.execute(
            "INSERT OR IGNORE INTO prompt_categories (id, name, sort_order, is_builtin, created_at)
             VALUES (?1, ?2, ?3, 0, ?4)",
            params![
                format!("cat-{}", Uuid::new_v4().simple()),
                trimmed,
                max_order + 1,
                now
            ],
        )
        .map_err(|e| format!("新建提示词分类失败: {}", e))?;
        self.list_prompt_categories()
    }

    pub fn list_prompts(&self) -> Result<Vec<PromptDto>, String> {
        let conn = self.connect()?;
        let mut stmt = conn
            .prepare(
                "SELECT p.id, p.category_id, COALESCE(c.name, '日常使用'), p.title, p.content, p.tags_json, p.is_favorite, p.updated_at
                 FROM prompts p
                 LEFT JOIN prompt_categories c ON c.id = p.category_id
                 ORDER BY p.is_favorite DESC, p.updated_at DESC",
            )
            .map_err(|e| format!("查询提示词失败: {}", e))?;
        let rows = stmt
            .query_map([], |r| {
                let tags_raw: String = r.get(5)?;
                let tags: Vec<String> = serde_json::from_str(&tags_raw).unwrap_or_default();
                Ok(PromptDto {
                    id: r.get(0)?,
                    category_id: r.get(1)?,
                    category_name: r.get(2)?,
                    title: r.get(3)?,
                    content: r.get(4)?,
                    tags,
                    is_favorite: r.get::<_, i64>(6)? != 0,
                    updated_at: r.get(7)?,
                })
            })
            .map_err(|e| format!("读取提示词失败: {}", e))?;
        let mut out = Vec::new();
        for item in rows {
            out.push(item.map_err(|e| format!("解析提示词失败: {}", e))?);
        }
        Ok(out)
    }

    pub fn upsert_prompt(&self, input: PromptInput) -> Result<Vec<PromptDto>, String> {
        if input.title.trim().is_empty() || input.content.trim().is_empty() {
            return Err("提示词标题与正文均不能为空".to_string());
        }
        let conn = self.connect()?;
        let now = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let tags_json = serde_json::to_string(&input.tags).unwrap_or_else(|_| "[]".to_string());
        let fav = if input.is_favorite { 1 } else { 0 };

        match input.id.filter(|s| !s.trim().is_empty()) {
            Some(id) => {
                conn.execute(
                    "UPDATE prompts
                     SET category_id = ?1, title = ?2, content = ?3, tags_json = ?4, is_favorite = ?5, updated_at = ?6
                     WHERE id = ?7",
                    params![
                        input.category_id.trim(),
                        input.title.trim(),
                        input.content,
                        tags_json,
                        fav,
                        now,
                        id
                    ],
                )
                .map_err(|e| format!("更新提示词失败: {}", e))?;
            }
            None => {
                conn.execute(
                    "INSERT INTO prompts (id, category_id, title, content, tags_json, is_favorite, sort_order, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7, ?7)",
                    params![
                        Uuid::new_v4().to_string(),
                        input.category_id.trim(),
                        input.title.trim(),
                        input.content,
                        tags_json,
                        fav,
                        now
                    ],
                )
                .map_err(|e| format!("新增提示词失败: {}", e))?;
            }
        }
        self.list_prompts()
    }

    pub fn delete_prompt(&self, id: &str) -> Result<Vec<PromptDto>, String> {
        let conn = self.connect()?;
        conn.execute("DELETE FROM prompts WHERE id = ?1", params![id])
            .map_err(|e| format!("删除提示词失败: {}", e))?;
        self.list_prompts()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_12_tables_and_account_isolation() {
        let temp_root = std::env::temp_dir().join(format!("aihub_test_{}", Uuid::new_v4().simple()));
        let db = Database::open(&temp_root).expect("db init should succeed");
        assert_eq!(db.schema_version().unwrap(), CURRENT_SCHEMA_VERSION);

        // Verify all 12 required tables exist
        let conn = db.connect().unwrap();
        let required_tables = [
            "platforms",
            "accounts",
            "account_groups",
            "tags",
            "account_tags",
            "proxy_configs",
            "subscriptions",
            "usage_records",
            "prompts",
            "prompt_categories",
            "launch_history",
            "settings",
        ];
        for tbl in required_tables {
            let cnt: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
                    params![tbl],
                    |r| r.get(0),
                )
                .unwrap();
            assert_eq!(cnt, 1, "Table {} must exist", tbl);
        }

        // Add two accounts on the SAME platform (ChatGPT) and verify distinct UUID directories
        let acc1 = db
            .upsert_account(AccountInput {
                id: None,
                platform_id: "chatgpt".to_string(),
                nickname: "ChatGPT 主号".to_string(),
                notes: "测试1".to_string(),
                email: "a@example.com".to_string(),
                group_id: "grp-stock".to_string(),
                tag_names: vec!["Plus".to_string(), "主力".to_string()],
                plan_type: "Plus".to_string(),
                start_date: "2026-12-01".to_string(),
                expire_date: "2026-12-30".to_string(),
                custom_reset_time: "每3小时".to_string(),
                quota_status: "known".to_string(),
                quota_text: "剩余充足".to_string(),
                launch_mode: "browser_isolated".to_string(),
                custom_exe_path: String::new(),
                browser: "edge".to_string(),
                window_mode: "standard".to_string(),
                network_mode: "proxy".to_string(),
                proxy_config_id: "px-local-7890".to_string(),
                custom_url: String::new(),
                is_favorite: true,
                is_pinned: true,
            })
            .expect("acc1 created");

        let acc2 = db
            .upsert_account(AccountInput {
                id: None,
                platform_id: "chatgpt".to_string(),
                nickname: "ChatGPT 副号".to_string(),
                notes: "测试2".to_string(),
                email: String::new(),
                group_id: "grp-code".to_string(),
                tag_names: vec!["工作".to_string()],
                plan_type: "Free".to_string(),
                start_date: String::new(),
                expire_date: String::new(),
                custom_reset_time: String::new(),
                quota_status: "unknown".to_string(),
                quota_text: String::new(),
                launch_mode: "browser_app".to_string(),
                custom_exe_path: String::new(),
                browser: "chrome".to_string(),
                window_mode: "app".to_string(),
                network_mode: "direct".to_string(),
                proxy_config_id: String::new(),
                custom_url: String::new(),
                is_favorite: false,
                is_pinned: false,
            })
            .expect("acc2 created");

        assert_ne!(acc1.id, acc2.id);
        assert_ne!(acc1.profile_uuid, acc2.profile_uuid);
        assert!(temp_root.join("profiles").join(&acc1.profile_uuid).exists());
        assert!(temp_root.join("profiles").join(&acc2.profile_uuid).exists());
        assert_eq!(acc1.tags.len(), 2);
        assert_eq!(acc2.usage.display_text, "未知");

        // Test archive & restore
        db.set_accounts_archived(&[acc2.id.clone()], true).unwrap();
        assert!(db.get_account(&acc2.id).unwrap().is_archived);
        db.set_accounts_archived(&[acc2.id.clone()], false).unwrap();
        assert!(!db.get_account(&acc2.id).unwrap().is_archived);

        let _ = fs::remove_dir_all(&temp_root);
    }

    #[test]
    fn test_v1_to_v2_migration_preserves_accounts_and_proxies() {
        let temp_root = std::env::temp_dir().join(format!("aihub_mig_{}", Uuid::new_v4().simple()));
        ensure_standard_dirs(&temp_root).unwrap();
        let db_path = temp_root.join("database").join("aihub.db");

        // Build a synthetic V1.0 database matching user's live V1.0 structure
        {
            let conn = Connection::open(&db_path).unwrap();
            conn.execute_batch(
                "
                CREATE TABLE schema_migrations (version INTEGER PRIMARY KEY, description TEXT NOT NULL, applied_at TEXT NOT NULL);
                CREATE TABLE platforms (platform_id TEXT PRIMARY KEY, platform_name TEXT NOT NULL, official_url TEXT NOT NULL, icon TEXT NOT NULL DEFAULT '', color TEXT NOT NULL DEFAULT '#205EA6', category TEXT NOT NULL DEFAULT '通用', sort_order INTEGER NOT NULL DEFAULT 0, enabled INTEGER NOT NULL DEFAULT 1, is_builtin INTEGER NOT NULL DEFAULT 0, notes TEXT NOT NULL DEFAULT '', created_at TEXT NOT NULL, updated_at TEXT NOT NULL);
                CREATE TABLE account_groups (id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE, color TEXT NOT NULL DEFAULT '#24837B', sort_order INTEGER NOT NULL DEFAULT 0, created_at TEXT NOT NULL);
                CREATE TABLE tags (id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE, color TEXT NOT NULL DEFAULT '#5E409D', created_at TEXT NOT NULL);
                CREATE TABLE proxy_configs (id TEXT PRIMARY KEY, name TEXT NOT NULL, proxy_type TEXT NOT NULL, host TEXT NOT NULL DEFAULT '', port INTEGER NOT NULL DEFAULT 0, username TEXT NOT NULL DEFAULT '', password_encrypted TEXT NOT NULL DEFAULT '', notes TEXT NOT NULL DEFAULT '', last_ip TEXT NOT NULL DEFAULT '', last_region TEXT NOT NULL DEFAULT '', last_latency_ms INTEGER, last_checked_at TEXT NOT NULL DEFAULT '', sort_order INTEGER NOT NULL DEFAULT 0, created_at TEXT NOT NULL, updated_at TEXT NOT NULL);
                CREATE TABLE accounts (id TEXT PRIMARY KEY, platform_id TEXT NOT NULL, nickname TEXT NOT NULL, notes TEXT NOT NULL DEFAULT '', email TEXT NOT NULL DEFAULT '', group_id TEXT NOT NULL DEFAULT '', browser TEXT NOT NULL DEFAULT 'edge', window_mode TEXT NOT NULL DEFAULT 'standard', network_mode TEXT NOT NULL DEFAULT 'system', proxy_config_id TEXT NOT NULL DEFAULT '', custom_url TEXT NOT NULL DEFAULT '', is_favorite INTEGER NOT NULL DEFAULT 0, is_pinned INTEGER NOT NULL DEFAULT 0, is_archived INTEGER NOT NULL DEFAULT 0, sort_order INTEGER NOT NULL DEFAULT 0, profile_uuid TEXT NOT NULL UNIQUE, last_launched_at TEXT NOT NULL DEFAULT '', created_at TEXT NOT NULL, updated_at TEXT NOT NULL);
                CREATE TABLE account_tags (account_id TEXT NOT NULL, tag_id TEXT NOT NULL, PRIMARY KEY (account_id, tag_id));
                CREATE TABLE subscriptions (id TEXT PRIMARY KEY, account_id TEXT NOT NULL UNIQUE, plan_type TEXT NOT NULL DEFAULT 'Free', start_date TEXT NOT NULL DEFAULT '', expire_date TEXT NOT NULL DEFAULT '', custom_reset_time TEXT NOT NULL DEFAULT '', updated_at TEXT NOT NULL);
                CREATE TABLE usage_records (id TEXT PRIMARY KEY, account_id TEXT NOT NULL, quota_status TEXT NOT NULL DEFAULT 'unknown', quota_text TEXT NOT NULL DEFAULT '', provider_type TEXT NOT NULL DEFAULT 'local_manual_v1', recorded_at TEXT NOT NULL, notes TEXT NOT NULL DEFAULT '');
                CREATE TABLE prompt_categories (id TEXT PRIMARY KEY, name TEXT NOT NULL UNIQUE, sort_order INTEGER NOT NULL DEFAULT 0, is_builtin INTEGER NOT NULL DEFAULT 0, created_at TEXT NOT NULL);
                CREATE TABLE prompts (id TEXT PRIMARY KEY, category_id TEXT NOT NULL, title TEXT NOT NULL, content TEXT NOT NULL, tags_json TEXT NOT NULL DEFAULT '[]', is_favorite INTEGER NOT NULL DEFAULT 0, sort_order INTEGER NOT NULL DEFAULT 0, created_at TEXT NOT NULL, updated_at TEXT NOT NULL);
                CREATE TABLE launch_history (id TEXT PRIMARY KEY, account_id TEXT NOT NULL, account_nickname TEXT NOT NULL, platform_name TEXT NOT NULL, browser TEXT NOT NULL, window_mode TEXT NOT NULL, network_label TEXT NOT NULL, action_type TEXT NOT NULL, launched_at TEXT NOT NULL);
                CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at TEXT NOT NULL);

                INSERT INTO schema_migrations VALUES (1, 'V1.0', '2026-12-27 12:00:00');
                INSERT INTO platforms VALUES ('chatgpt', 'ChatGPT', 'https://chatgpt.com/', 'GPT', '#66800B', '海外', 1, 1, 1, '', '2026-12-27', '2026-12-27');
                INSERT INTO platforms VALUES ('gemini', 'Gemini', 'https://gemini.google.com/', 'GEM', '#205EA6', '海外', 2, 1, 1, '', '2026-12-27', '2026-12-27');
                INSERT INTO platforms VALUES ('workbuddy', 'WorkBuddy', 'https://workbuddy.ai/', 'WB', '#24837B', '办公', 12, 1, 1, '', '2026-12-27', '2026-12-27');
                INSERT INTO proxy_configs VALUES ('px-gpt', 'ChatGPT 美国高速01', 'http', '127.0.0.1', 17901, '', '', '', '', '', NULL, '', 4, '2026-12-27', '2026-12-27');
                INSERT INTO proxy_configs VALUES ('px-gem', 'Gemini 香港高速01', 'http', '127.0.0.1', 17902, '', '', '', '', '', NULL, '', 5, '2026-12-27', '2026-12-27');
                INSERT INTO accounts VALUES ('acc-1', 'chatgpt', 'ChatGPT 主号', '', '', '', 'chrome', 'app', 'proxy', 'px-gpt', '', 1, 1, 0, 1, '11111111-1111-1111-1111-111111111111', '', '2026-12-27', '2026-12-27');
                INSERT INTO accounts VALUES ('acc-2', 'workbuddy', 'WorkBuddy 账号', '', '', '', 'edge', 'standard', 'direct', '', '', 0, 0, 0, 2, '22222222-2222-2222-2222-222222222222', '', '2026-12-27', '2026-12-27');
                ",
            )
            .unwrap();
        }

        let db = Database::open(&temp_root).expect("V1->V2 migration should succeed");
        assert_eq!(db.schema_version().unwrap(), 2);

        let accounts = db.list_accounts().unwrap();
        assert_eq!(accounts.len(), 2);
        let a1 = accounts.iter().find(|a| a.id == "acc-1").unwrap();
        assert_eq!(a1.launch_mode, "browser_app");
        assert_eq!(a1.proxy_config_id, "px-gpt");
        assert_eq!(a1.network_label, "ChatGPT 专用线路");
        assert_eq!(a1.profile_uuid, "11111111-1111-1111-1111-111111111111");

        let a2 = accounts.iter().find(|a| a.id == "acc-2").unwrap();
        assert_eq!(a2.launch_mode, "browser_isolated");
        assert_eq!(a2.platform_name, "WorkBuddy 国内版");

        let proxies = db.list_proxies().unwrap();
        assert_eq!(proxies.iter().find(|p| p.id == "px-gpt").unwrap().port, 17901);
        assert_eq!(proxies.iter().find(|p| p.id == "px-gem").unwrap().name, "Gemini 专用线路");

        let plats = db.list_platforms().unwrap();
        assert!(plats.iter().any(|p| p.platform_id == "antigravity"));
        assert!(plats.iter().any(|p| p.platform_id == "workbuddy_ai"));

        let _ = fs::remove_dir_all(&temp_root);
    }
}
