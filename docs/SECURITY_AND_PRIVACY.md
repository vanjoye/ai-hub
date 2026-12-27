# AI Hub（智匣）V1.0 安全与隐私说明

## 1. 本地优先与零上报承诺

本软件遵循严格的 **Local-First（本地优先）** 原则，代码中**完全不包含**：
- 开发者云端账号或注册登录系统
- 开发者数据收集后台、遥测（Telemetry）或用户行为统计 SDK
- 广告系统、远程脚本执行、远程前端热更新或强制更新模块
- 未经授权的开机自启动注册表项写入

## 2. 账号凭证与浏览器安全边界

1. **零密码与零 Cookie 接触**：
   - 添加账号时不需要、也不提供平台登录密码输入框。
   - 每个账号通过独立 UUID 绑定专属 `--user-data-dir`（位于 `<DataRoot>/profiles/<UUID>/`），用户在真实正版 Microsoft Edge 或 Google Chrome 中自行登录，登录态、Cookie、IndexedDB 均由 Chromium 浏览器自身机制保存。
   - 严禁访问、复制或读取用户日常浏览器的默认 `User Data` 目录（代码 `validation.rs` 中已建立硬拦截规则并覆盖单元测试）。
2. **禁止削弱浏览器安全机制**：
   - 启动浏览器严格使用独立参数数组 `Command::new(exe).args(&args)`，杜绝字符串拼接命令注入。
   - **绝不附加** `--no-sandbox`、`--disable-web-security`、`--ignore-certificate-errors`、`--remote-debugging-port` 等危险参数。
   - **不实现**任何浏览器指纹伪装或绕过第三方安全验证的逻辑。
   - **说明**：浏览器 `user-data-dir` 配置文件隔离用于隔离不同网页会话的 Cookie 与站点存储，不等同于操作系统虚拟机/容器级内核安全隔离。
3. **不误关用户日常浏览器**：
   - 关闭指定账号时，仅检索命令行匹配 `profiles\<该账号UUID>` 且不含 `--type=` 的主浏览器进程窗口句柄，发送标准 `WM_CLOSE` 消息；绝不执行全局 `taskkill /IM chrome.exe` 或 `msedge.exe`。

## 3. Windows DPAPI 敏感配置加密与认证代理保护

- `proxy_configs` 中的可选代理密码在落盘写入 SQLite 前，统一调用 Windows 系统级 `CryptProtectData`（`CRYPTPROTECT_UI_FORBIDDEN`）绑定当前 Windows 用户密钥加密为 `dpapi:<Base64>`。
- 前端只接收 `hasPassword: boolean` 状态位，密码明文不回传至前端 DOM。
- 当代理配置含用户名或密码时，明确标记为 **「浏览器启动暂不支持认证代理」**，严禁将密码拼接进浏览器进程命令行参数，防止同机其他进程通过枚举进程命令行窃取代理凭证。

## 4. Tauri 权限收敛、日志脱敏与安全备份

- **Tauri Capabilities**：仅开启 `core:default` 基础窗口与事件通信权限，未向前端暴露通用 `shell:allow-execute` 或任意文件系统读写接口；第三方 AI 网站一律由外部独立正版浏览器打开，绝不加载进具有 Tauri IPC 特权的管理界面。
- **URL 与路径强校验**：拒绝 `javascript:`、`file:`、`data:`、`vbscript:` 等危险协议；手动指定浏览器可执行文件路径时强制校验实际文件存在且属于合法浏览器主程序名（`msedge.exe` / `chrome.exe` 等）。
- **日志自动脱敏**：`logs/aihub.log` 自动清洗 URL 查询参数（`?[REDACTED]`）、内嵌凭证、`password=/token=/cookie=` 键值与 `dpapi:` 字段。
- **脱敏备份**：`<DataRoot>/backups/` 生成的备份 JSON 默认只包含账号管理结构、平台、提示词与常规设置，**不包含浏览器登录数据目录与任何代理密码**。
