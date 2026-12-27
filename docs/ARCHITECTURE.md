# AI Hub（智匣）V1.0 项目架构说明

## 1. 架构设计总览

**AI Hub（智匣）V1.0** 采用本地优先（Local-First）、零后台服务端、模块化分层的 **Tauri 2 + Rust + React** 桌面架构：

```
┌─────────────────────────────────────────────────────────────────────────┐
│                    前端表现与交互层 (WebView2 / React 18)                │
│  Tailwind CSS + Lexoki/Flexoki 三态主题 + shadcn 风格组件 + Zustand 状态 │
│  ┌──────────┬──────────────┬───────────┬───────────┬──────────────────┐ │
│  │ 工作台首页 │ 账号列表/卡片 │ 独立网络库 │ 变量提示词 │ 平台管理与设置备份 │ │
│  └──────────┴──────────────┴───────────┴───────────┴──────────────────┘ │
└───────────────────────────────────┬─────────────────────────────────────┘
                                    │ Tauri 2 受限安全 IPC (Commands & Events)
┌───────────────────────────────────▼─────────────────────────────────────┐
│                        Rust 本地核心业务层 (src-tauri)                   │
│  ┌──────────────┐ ┌──────────────┐ ┌──────────────┐ ┌────────────────┐  │
│  │  browser.rs  │ │  network.rs  │ │   db.rs      │ │    win32.rs    │  │
│  │ UUID目录隔离 │ │ 手动IP连通测 │ │ SQLite 12表  │ │ Windows DPAPI  │  │
│  │ 进程锁&窗口切│ │ 认证代理拦截 │ │ 事务与迁移   │ │ HWND激活&关闭  │  │
│  └──────┬───────┘ └──────┬───────┘ └──────┬───────┘ └────────┬───────┘  │
│         │                │                │                  │          │
│  ┌──────▼────────────────▼────────────────▼──────────────────▼───────┐  │
│  │ validation.rs (协议/路径/UUID校验) · logger.rs (日志自动脱敏)      │  │
│  │ usage.rs (UsageProvider 额度扩展接口) · backup.rs · tray.rs        │  │
│  └───────────────────────────────────────────────────────────────────┘  │
└───────────────┬─────────────────────────────────────────┬───────────────┘
                │ 独立参数数组启动                         │ 本地磁盘落盘
┌───────────────▼────────────────────┐    ┌───────────────▼───────────────┐
│ 本机正版 Microsoft Edge / Chrome   │    │  本地隔离数据目录 (<DataRoot>) │
│ --user-data-dir=profiles/<UUID>    │    │  ├─ profiles/<UUID>/          │
│ --proxy-server=... (按账号独立绑定)│    │  ├─ database/aihub.db         │
│ 浏览器自身独立管理 Cookie / 登录态 │    │  ├─ logs/aihub.log            │
└────────────────────────────────────┘    │  ├─ backups/*.json            │
                                          │  └─ config/                   │
                                          └───────────────────────────────┘
```

## 2. 核心目录与代码模块划分

### 后端模块 (`src-tauri/src/`)
- `main.rs`：Tauri 2 应用初始化、桌面快捷方式 `--launch <UUID>` 静默直达入口、窗口尺寸/最大化状态记忆恢复、受控 IPC 命令注册表。
- `db.rs`：SQLite (`WAL` 模式 + 外键约束) 12 张核心数据表定义、`schema_migrations` 版本迁移引擎、全部参数化 SQL 查询。
- `win32.rs`：通过 Windows 原生 `crypt32.dll` 调用 `CryptProtectData` / `CryptUnprotectData` 实现当前系统账户绑定的 DPAPI 加密；通过 `user32.dll` 实现指定进程 `Chrome_WidgetWin_1` 窗口枚举、线程输入附着前台激活（`SetForegroundWindow`）、安全单实例 `WM_CLOSE` 关闭及多窗口分屏排列。
- `browser.rs`：本机正版 Edge / Chrome 自动探测与自定义路径校验、`<DataRoot>/profiles/<UUID>` 隔离目录生命周期、基于 Chromium `lockfile` 文件独占写锁与非 `--type=` 主进程命令行的跨重启实时状态识别、独立参数数组安全启动。
- `network.rs`：5 种网络模式路由、认证代理入参拦截、用户手动触发的出口 IP/地区/延迟探测。
- `usage.rs`：统一的 `UsageProvider` Trait 接口与 `LocalHonestUsageProvider` 实现，杜绝伪造剩余额度。
- `validation.rs`：HTTP/HTTPS 协议白名单（拦截 `javascript:` / `file:` / `data:`）、日常浏览器 `User Data` 目录保护、UUID 目录防穿越校验。
- `logger.rs`：本地滚动日志与 URL 查询串、凭证、`dpapi:` 密文自动脱敏。
- `backup.rs`：不含代理密码与浏览器 Cookie 的安全管理配置导入导出。
- `tray.rs`：Windows 系统托盘动态菜单（最近使用、收藏账号、运行中窗口快速切换、三种退出策略）。

### 前端模块 (`src/`)
- `store/useHubStore.ts`：Zustand 集中状态管理、浅色/深色/跟随系统三态主题解析、低开销运行态同步（窗口隐藏时自动暂停轮询）。
- `components/Sidebar.tsx`：210px 可折叠导航栏、数据库驱动动态平台菜单、隐藏空平台开关。
- `components/WorkbenchView.tsx`：4 项真实统计卡片、固定/最近账号、平台快捷入口、7天/3天/当天到期提醒与真实启动历史。
- `components/AccountListView.tsx` & `AccountModal.tsx`：圆角列表/网格卡片双视图、模糊搜索与四维筛选、拖拽排序、批量归档、完整 12 字段编辑与安全删除确认框。
- `components/NetworkView.tsx`：独立代理节点库、自定义第三方检测地址、手动连通性测试。
- `components/PromptsView.tsx`：8 大内置分类 + 自定义分类、`{{变量}}` 动态模板解析填充弹窗、JSON 导入导出。
- `components/PlatformsAndSettingsView.tsx`：自定义平台管理（含本地图标上传与颜色定制）、系统设置与脱敏备份恢复。
