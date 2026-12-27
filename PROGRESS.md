# AI Hub（智匣）V1.0 开发进度记录 (PROGRESS.md)

## 当前完成阶段
- **阶段一至阶段五全部完成（V1.0 正式交付就绪）**

## 已完成功能
1. **数据库层（SQLite 12表 + 迁移引擎）**：`platforms`、`accounts`、`account_groups`、`tags`、`account_tags`、`proxy_configs`、`subscriptions`、`usage_records`、`prompts`、`prompt_categories`、`launch_history`、`settings` 及 `schema_migrations` 全部落地并通过单元测试。
2. **浏览器隔离与窗口控制层**：每个账号绑定独立 UUID 的 `profiles/<UUID>`，自动探测与手动校验本机正版 Edge/Chrome，支持普通窗口与 `--app` 窗口，支持跨重启状态识别、重复点击激活既有窗口、多窗口分屏并排以及不伤及日常浏览器的单实例 `WM_CLOSE` 安全关闭。
3. **独立网络与安全加密层**：支持系统默认、直连、HTTP、HTTPS、SOCKS5；代理密码经 Windows DPAPI (`CryptProtectData`) 加密存储；认证代理明确标记浏览器暂不支持并阻止密码入参；支持手动触发出口 IP 检测与自定义第三方检测接口。
4. **UI/UX 与工作台效率层**：严格遵循 Lexoki/Flexoki 浅色 (`#FFFCF0`) / 深色 (`#100F0F`) / 跟随系统三态配色；210px 可折叠导航栏；工作台 4 卡统计、7天/3天/当天到期提醒、`UsageProvider` 诚实额度接口、`{{变量}}` 模板提示词库、系统托盘动态菜单、窗口尺寸记忆、桌面快捷方式与脱敏备份恢复。
5. **打包、实测与文档**：通过 7 项 Rust 单元测试与多目录隔离实测；实测冷启动 `230 ms`、空闲内存 `30.43 MB`、空闲 CPU `0%`；已生成 `ai-hub.exe` 与 `AI Hub_1.0.0_x64-setup.exe` 及全套 14 项交付文档。

## 尚未完成的功能（规划为 V2.0 阶段二扩展）
- 在各大 AI 平台提供官方公开授权接口的前提下，基于已预留的 `UsageProvider` Trait 接入官方自动额度查询适配器。
- 本地回环代理鉴权转发器（以便未来让浏览器安全使用带账号密码的远端代理而无需暴露凭证）。

## 当前问题
- 无已知阻塞 Bug。编译期间 `tauri-build` 提示 `STATIC_VCRUNTIME` 环境变量弃用警告（不影响构建产物与动态 CRT 运行）。

## 关键技术决策
- **运行态零数据库脏状态**：`accounts` 表不存 `is_running`，始终以 `<DataRoot>/profiles/<UUID>/lockfile` 文件写锁 + 进程命令行动态判定为准。
- **默认数据根目录**：当系统存在 D 盘时默认使用 `D:\AIHub`（含 `profiles`, `database`, `logs`, `backups`, `config` 五大标准目录），无 D 盘时回退至 `%LOCALAPPDATA%\AIHub`，用户亦可在「设置」中随时切换。

## 下一步工作
- 用户可直接在已启动的 `AI Hub · 智匣 V1.0` 中添加常用 AI 账号并在真实浏览器中完成首次登录。

## 运行与构建命令
- 一键开发模式：`scripts\dev.bat`（或 `powershell -ExecutionPolicy Bypass -File scripts\dev.ps1`）
- 一键测试与打包：`scripts\build.bat`（或 `powershell -ExecutionPolicy Bypass -File scripts\build.ps1`）
