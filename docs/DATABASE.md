# AI Hub（智匣）V1.0 数据库结构说明

数据库引擎：**SQLite 3**（启用 `PRAGMA journal_mode = WAL;` 与 `PRAGMA foreign_keys = ON;`）  
存储位置：`<DataRoot>/database/aihub.db`  
迁移机制：通过 `schema_migrations` 表维护版本号（当前 `V1`），启动时在事务内自动校验并执行增量迁移。所有 SQL 操作均使用参数化绑定。

---

## 数据表清单（12 张核心业务表 + 1 张迁移版本表）

### 1. `schema_migrations`（版本迁移记录表）
| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `version` | `INTEGER PRIMARY KEY` | 数据库版本号（V1.0 为 `1`） |
| `description` | `TEXT NOT NULL` | 迁移版本描述 |
| `applied_at` | `TEXT NOT NULL` | 本地执行时间 |

### 2. `platforms`（AI 平台配置表）
预置 12 个主流 AI 平台（ChatGPT、Gemini、Claude、Muse、Cue、Grok、DeepSeek、豆包、Kimi、通义千问、腾讯元宝、WorkBuddy），并支持用户自定义扩展。
| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `platform_id` | `TEXT PRIMARY KEY` | 平台唯一标识（如 `chatgpt` 或 `custom-<uuid>`） |
| `platform_name` | `TEXT NOT NULL` | 平台显示名称 |
| `official_url` | `TEXT NOT NULL` | 经校验的 HTTPS/HTTP 官方入口网址 |
| `icon` | `TEXT NOT NULL` | 简称字符或本地上传图片的 `data:image/*` Base64 |
| `color` | `TEXT NOT NULL` | 平台主题色 Hex |
| `category` | `TEXT NOT NULL` | 平台分类 |
| `sort_order` | `INTEGER NOT NULL` | 导航排序序号 |
| `enabled` | `INTEGER NOT NULL` | 是否启用显示（`1` 启用 / `0` 禁用） |
| `is_builtin` | `INTEGER NOT NULL` | 是否为系统预置平台 |
| `notes` | `TEXT NOT NULL` | 备注说明 |
| `created_at` / `updated_at` | `TEXT NOT NULL` | 创建与更新时间 |

### 3. `accounts`（AI 账号主表）
| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | `TEXT PRIMARY KEY` | 账号 UUID v4 |
| `platform_id` | `TEXT NOT NULL` | 外键关联 `platforms(platform_id)` |
| `nickname` | `TEXT NOT NULL` | 账号昵称 |
| `notes` | `TEXT NOT NULL` | 账号备注（不存平台登录密码） |
| `email` | `TEXT NOT NULL` | 可选邮箱标识 |
| `group_id` | `TEXT NOT NULL` | 关联分组 ID |
| `browser` | `TEXT NOT NULL` | 指定浏览器（`edge` / `chrome`） |
| `window_mode` | `TEXT NOT NULL` | 打开形态（`standard` 普通独立窗口 / `app` 应用窗口） |
| `network_mode` | `TEXT NOT NULL` | 网络模式（`system` / `direct` / `proxy`） |
| `proxy_config_id` | `TEXT NOT NULL` | 当 `network_mode='proxy'` 时绑定的代理 ID |
| `custom_url` | `TEXT NOT NULL` | 可选自定义启动网址 |
| `is_favorite` | `INTEGER NOT NULL` | 是否收藏 |
| `is_pinned` | `INTEGER NOT NULL` | 是否固定在工作台首页 |
| `is_archived` | `INTEGER NOT NULL` | 是否已归档 |
| `sort_order` | `INTEGER NOT NULL` | 拖拽排序序号 |
| `profile_uuid` | `TEXT NOT NULL UNIQUE` | 对应 `profiles/<profile_uuid>/` 的独立 UUID |
| `last_launched_at` | `TEXT NOT NULL` | 最后启动/切换时间 |
| `created_at` / `updated_at` | `TEXT NOT NULL` | 创建与更新时间 |

> **运行状态说明**：数据库中绝不持久化 `is_running` 字段，所有在线/未打开状态均由后端实时探测 `profiles/<profile_uuid>/lockfile` 文件锁与进程命令行得出。

### 4. `account_groups`（账号分组表）
| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | `TEXT PRIMARY KEY` | 分组 ID |
| `name` | `TEXT NOT NULL UNIQUE` | 分组名称（预置股票投研、自媒体创作、编程开发等） |
| `color` | `TEXT NOT NULL` | 分组标识色 |
| `sort_order` | `INTEGER NOT NULL` | 排序序号 |
| `created_at` | `TEXT NOT NULL` | 创建时间 |

### 5. `tags`（标签字典表）
| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | `TEXT PRIMARY KEY` | 标签 ID |
| `name` | `TEXT NOT NULL UNIQUE` | 标签名 |
| `color` | `TEXT NOT NULL` | 标签颜色 |
| `created_at` | `TEXT NOT NULL` | 创建时间 |

### 6. `account_tags`（账号与标签多对多关联表）
| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `account_id` | `TEXT NOT NULL` | 级联外键 `accounts(id) ON DELETE CASCADE` |
| `tag_id` | `TEXT NOT NULL` | 级联外键 `tags(id) ON DELETE CASCADE` |

### 7. `proxy_configs`（独立代理配置表）
| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | `TEXT PRIMARY KEY` | 代理配置 ID |
| `name` | `TEXT NOT NULL` | 节点名称（如 `本地分流 7890`、`日本01`） |
| `proxy_type` | `TEXT NOT NULL` | `direct` / `http` / `https` / `socks5` |
| `host` | `TEXT NOT NULL` | 代理主机（如 `127.0.0.1`） |
| `port` | `INTEGER NOT NULL` | 代理端口（`1~65535`） |
| `username` | `TEXT NOT NULL` | 可选用户名 |
| `password_encrypted` | `TEXT NOT NULL` | **Windows DPAPI (`dpapi:...`) 密文**，绝不明文落盘 |
| `notes` | `TEXT NOT NULL` | 备注 |
| `last_ip` / `last_region` | `TEXT NOT NULL` | 最近手动检测的出口 IP 与地区 |
| `last_latency_ms` | `INTEGER` | 最近手动检测延迟（毫秒） |
| `last_checked_at` | `TEXT NOT NULL` | 最近检测时间 |
| `sort_order` | `INTEGER NOT NULL` | 排序序号 |
| `created_at` / `updated_at` | `TEXT NOT NULL` | 创建与更新时间 |

### 8. `subscriptions`（账号订阅周期表）
| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | `TEXT PRIMARY KEY` | 订阅记录 UUID |
| `account_id` | `TEXT NOT NULL UNIQUE` | 级联外键 `accounts(id) ON DELETE CASCADE` |
| `plan_type` | `TEXT NOT NULL` | 订阅等级（`Free` / `Plus` / `Pro` / `Max` / `Team` 等） |
| `start_date` | `TEXT NOT NULL` | 订阅开始日期 (`YYYY-MM-DD`) |
| `expire_date` | `TEXT NOT NULL` | 订阅到期日期 (`YYYY-MM-DD`，驱动 7天/3天/当天提醒) |
| `custom_reset_time` | `TEXT NOT NULL` | 自定义额度重置周期说明 |
| `updated_at` | `TEXT NOT NULL` | 更新时间 |

### 9. `usage_records`（额度记录表）
| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | `TEXT PRIMARY KEY` | 记录 UUID |
| `account_id` | `TEXT NOT NULL` | 级联外键 `accounts(id) ON DELETE CASCADE` |
| `quota_status` | `TEXT NOT NULL` | `known` / `unknown` / `unsupported` / `manual_needed` |
| `quota_text` | `TEXT NOT NULL` | 手动记录的真实额度描述 |
| `provider_type` | `TEXT NOT NULL` | 提供方标识（阶段一为 `local_manual_v1`） |
| `recorded_at` | `TEXT NOT NULL` | 记录时间 |
| `notes` | `TEXT NOT NULL` | 补充说明 |

### 10. `prompt_categories`（提示词分类表）
预置 8 个标准分类（股票研究、产业链分析、自媒体创作、图像生成、视频制作、英语学习、编程开发、日常使用）并支持新增自定义分类。
| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | `TEXT PRIMARY KEY` | 分类 ID |
| `name` | `TEXT NOT NULL UNIQUE` | 分类名称 |
| `sort_order` | `INTEGER NOT NULL` | 排序序号 |
| `is_builtin` | `INTEGER NOT NULL` | 是否内置 |
| `created_at` | `TEXT NOT NULL` | 创建时间 |

### 11. `prompts`（本地提示词库表）
| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | `TEXT PRIMARY KEY` | 提示词 UUID |
| `category_id` | `TEXT NOT NULL` | 外键 `prompt_categories(id)` |
| `title` | `TEXT NOT NULL` | 标题 |
| `content` | `TEXT NOT NULL` | 支持 `{{变量名}}` 模板的提示词内容 |
| `tags_json` | `TEXT NOT NULL` | JSON 数组标签 |
| `is_favorite` | `INTEGER NOT NULL` | 是否收藏 |
| `sort_order` | `INTEGER NOT NULL` | 排序序号 |
| `created_at` / `updated_at` | `TEXT NOT NULL` | 创建与更新时间 |

### 12. `launch_history`（账号启动与切换历史表）
| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | `TEXT PRIMARY KEY` | 记录 UUID |
| `account_id` | `TEXT NOT NULL` | 账号 UUID |
| `account_nickname` | `TEXT NOT NULL` | 账号昵称快照 |
| `platform_name` | `TEXT NOT NULL` | 平台名称快照 |
| `browser` / `window_mode` | `TEXT NOT NULL` | 使用浏览器及窗口模式 |
| `network_label` | `TEXT NOT NULL` | 启动时网络标识 |
| `action_type` | `TEXT NOT NULL` | `启动独立浏览器` 或 `切换至已打开窗口` |
| `launched_at` | `TEXT NOT NULL` | 本地时间戳 |

### 13. `settings`（应用本地键值设置表）
存储 `theme`（`light`/`dark`/`system`）、`sidebar_collapsed`、`hide_empty_platforms`、`view_mode`、`close_behavior`、`ip_check_url`、`custom_edge_path`、`custom_chrome_path`、`window_width`、`window_height`、`window_maximized` 等本地偏好。
