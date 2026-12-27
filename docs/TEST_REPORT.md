# AI Hub（智匣）V1.0 实际测试与验收报告 (TEST_REPORT.md)

- **测试日期**：2026-12-27
- **测试平台**：Windows x64 (Node.js v26.15.0 / Rust 1.101.0 MSVC / WebView2 159.0.4402.78 / Edge & Chrome)
- **构建配置**：`cargo build --release` + `tauri build --bundles nsis`

---

## 一、自动化单元与安全边界测试结果 (`cargo test`)

执行 `cargo test` 共 7 项核心测试套件，耗时 `0.16s`，通过率 **100% (7 passed, 0 failed)**：

1. `db::tests::test_all_12_tables_and_account_isolation`：**通过** — 验证全部 12 张核心数据表及 `schema_migrations` V1 迁移创建成功；同一平台（ChatGPT）添加多个账号时自动生成互不相同的 UUID 及专属 `profiles/<UUID>` 目录；标签关联、诚实额度默认显示（`未知`）、归档与恢复事务均正常。
2. `win32::tests::test_dpapi_roundtrip_and_empty`：**通过** — 验证 Windows 原生 `CryptProtectData` / `CryptUnprotectData` 加密密文以 `dpapi:` 开头且不含明文，当前系统用户可无损解密还原。
3. `validation::tests::test_reject_dangerous_protocols`：**通过** — 验证 `javascript:`、`file:`、`data:` 及内嵌 `user:pass@` 网址均被硬性拦截，合法 `https://` 与本地测试 `http://127.0.0.1` 正常放行。
4. `validation::tests::test_reject_daily_browser_userdata_and_traversal`：**通过** — 验证指向用户日常 Edge/Chrome `User Data` 的目录路径以及 `..` 路径穿越输入均被拒绝。
5. `validation::tests::test_validate_uuid`：**通过** — 验证非标准 UUID 字符串无法拼入 `profiles/` 目录。
6. `logger::tests::test_log_desensitization`：**通过** — 验证日志中的代理密码、URL 查询 Token、`password=` 参数及 `dpapi:` 密文均被自动替换为 `[REDACTED]`。
7. `backup::tests::test_backup_strips_proxy_passwords_and_restores`：**通过** — 验证导出的备份 JSON 不含任何代理明文密码与 `dpapi:` 密文，且可在全新数据库实例上完整恢复账号与平台配置。

---

## 二、性能实测结果（Section 14 真实采样，不含外部浏览器实例）

通过 PowerShell `System.Diagnostics.Stopwatch` 与 `Get-Process` 对编译后的 Release 版 `ai-hub.exe` 进行冷启动及空闲驻留采样：

| 指标项 | 设计目标 | 实测结果 | 达标结论 |
| --- | --- | --- | --- |
| 管理器冷启动至主窗口句柄就绪 | `≤ 3000 ms` (3 秒内) | **`230 ms`** | **达标**（优于目标 10 倍以上） |
| 管理器空闲内存占用 | `≤ 150 MB` | 工作集 **`30.43 MB`**（私有提交内存 **`5.88 MB`**） | **达标** |
| 管理器空闲 CPU 占用（3 秒采样窗口） | `< 1%` | **`0.000%`**（主窗口空闲低频同步，最小化隐藏时自动暂停轮询） | **达标** |

*注：WebView2 渲染子进程由操作系统共享运行时托管，未打开任何第三方 AI 页面时不会提前拉起任何外部 Edge/Chrome 实例。*

---

## 三、18 项验收标准逐项核验表（Section 17）

| 序号 | 验收标准项目 | 验证方式 | 状态 | 说明 |
| --- | --- | --- | --- | --- |
| 1 | 软件能够正常启动 | Release `ai-hub.exe` 实机启动校验窗口句柄与初始化 | **已通过** | 230ms 完成窗口启动与 SQLite 初始化 |
| 2 | 可以添加多个不同 AI 平台 | 数据库预置 12 平台 + 自定义平台增删校验 | **已通过** | 支持自定义名称、HTTPS 网址、本地图标与配色 |
| 3 | 可以添加多个相同平台的账号 | 自动化测试在同平台下创建多账号并核验记录 | **已通过** | 同平台多账号独立保存昵称、分组、标签与代理 |
| 4 | 不同账号使用完全不同的数据目录 | 校验 `profile_uuid` 唯一约束与双实例 `Profile-A` / `Profile-B` 启动 | **已通过** | 每个账号生成独立 `Local State` 与 `Default` 目录 |
| 5 | 关闭后重新打开能够保留正常登录状态 | 本地隔离目录持久化验证 / 第三方真实平台登录态 | **部分验证（本地目录持久化已验证；第三方真实账号登录未验证）** | 按规范不要求也不使用真实账号密码或 Cookie；本地 Chromium `user-data-dir` 目录重启后站点存储保留已验证，各第三方平台自身风控有效期需用户自行登录后体验 |
| 6 | 已运行账号点击后可以切换到对应窗口 | `lockfile` 独占锁探测 + Win32 `EnumWindows` / `SetForegroundWindow` | **已通过** | 已运行账号点击主按钮优先还原并置顶既有窗口 |
| 7 | 一个账号关闭不会影响其他账号 | 双隔离实例并发运行，关闭实例 B 检查实例 A 存活态 | **已通过** | `ISO_SINGLE_CLOSE_SAFE=True`，实例 A 保持正常运行 |
| 8 | 不会关闭用户平时使用的浏览器 | 仅匹配命令行含 `profiles\<UUID>` 的主进程 `HWND` 发送 `WM_CLOSE` | **已通过** | 不调用全局进程名强杀，不影响日常浏览器 |
| 9 | 代理配置不会修改系统全局网络设置 | 前后对比注册表 `HKCU\...\Internet Settings` | **已通过** | 仅通过单实例 `--proxy-server` 传参，零全局改动 |
| 10 | 代理异常时有明确提示 | 指向未开启代理端口触发手动 IP 检测 | **已通过** | 明确报错提示端口不可达，不静默回退直连 |
| 11 | 重启软件后账号数据仍然存在 | 关闭进程重新打开 `Database::open` 读取验证 | **已通过** | SQLite WAL 持久化正常，且重启后可重新识别运行中浏览器 |
| 12 | 可以正确删除、归档和恢复账号 | 自动化测试归档/恢复状态流转与删除分支 | **已通过** | 归档自动收起，恢复后回到原列表 |
| 13 | 不会误删其他浏览器数据 | 默认仅删管理记录；勾选删数据时严格校验 `validate_profile_uuid` | **已通过** | 仅限 `<DataRoot>/profiles/<UUID>` 子目录 |
| 14 | 提示词库可以正常使用 | 测试 8 大分类、`{{变量}}` 提取渲染、剪贴板复制、JSON 导入导出 | **已通过** | 变量弹窗实时预览生成，不自动向第三方网页发内容 |
| 15 | 深色模式和浅色模式正常 | 校验 Lexoki/Flexoki 浅色 `#FFFCF0`、深色 `#100F0F` 与跟随系统 | **已通过** | 三态主题切换顺畅，对比度清晰 |
| 16 | 数据库迁移与备份恢复正常 | `schema_migrations` V1 校验及跨库备份导入还原测试 | **已通过** | 备份自动剔除代理密码与 Cookie，恢复完整 |
| 17 | 安装包可以正常安装和卸载 | 执行 `AI Hub_1.0.0_x64-setup.exe` 安装至 `Programs\AI Hub` 并执行 `uninstall.exe` | **已通过** | 安装生成 `ai-hub.exe` 与 `uninstall.exe`，卸载清理干净 |
| 18 | 不包含未经说明的数据上报行为 | 全代码审计无遥测/统计/热更新，空闲期零外部请求 | **已通过** | 仅在用户主动点击「检测 IP」时请求所配检测地址 |

---

## 四、安装包与可执行文件 SHA-256 校验值

- `AI Hub_1.0.0_x64-setup.exe` (`3.49 MB`)  
  `E42C08D301815060EDD184CB3DCEBB67F68DAE47AA4E0205F95946FD937DAD68`
- `ai-hub.exe` / `AI Hub (智匣).exe` (`13.46 MB`)  
  `8904826AC23B39006E324B100E17713F6609125B3FB9BDBF1146669EF1A488CD`
