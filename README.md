# AI Hub · 智匣 V1.0

> 完全本地运行的 Windows AI 多账号隔离管理桌面工作台（Tauri 2 + Rust + React + Lexoki/Flexoki 视觉体系）

## 核心特性

1. **多平台 AI 账号集中管理**：预置 ChatGPT、Gemini、Claude、Muse、Cue、Grok、DeepSeek、豆包、Kimi、通义千问、腾讯元宝、WorkBuddy 等 12 个平台，支持添加任意自定义 HTTPS/HTTP 平台（支持上传本地图标与自定义配色）。
2. **真浏览器级目录隔离**：每个账号生成唯一 UUID，独立绑定 `<DataRoot>/profiles/<UUID>/` 作为本机正版 Microsoft Edge 或 Google Chrome 的 `--user-data-dir`，不接触用户日常浏览器默认数据目录，不读取或导入任何密码与 Cookie。
3. **独立网络与安全代理边界**：支持系统默认网络、直连、HTTP、HTTPS、SOCKS5 五种模式及本地多端口分流（如 `127.0.0.1:7890/7891/7892`）。代理密码通过 **Windows DPAPI** 系统级加密落盘；含认证的代理明确标记浏览器直传暂不支持，杜绝命令行明文泄露密码。
4. **智能窗口识别与切换**：结合 Chromium `lockfile` 独占文件锁与主进程命令行匹配，重复点击已运行账号自动激活置顶已有窗口，重启管理器后自动重新识别运行中账号，关闭单账号绝不误关用户日常浏览器。
5. **诚实额度订阅与变量提示词库**：支持 7 天 / 3 天 / 当天订阅到期提醒、阶段二 `UsageProvider` 扩展接口（不伪造百分比）；内置 8 大分类提示词库，支持 `{{变量}}` 弹窗动态填充生成与 JSON 导入导出。
6. **极致轻量与零遥测**：无云端后台、免注册、无遥测广告、无静默联网。实测管理器冷启动约 **230 ms**，空闲工作集内存约 **30.43 MB**，空闲 CPU 占用 **< 0.1%**。

---

## 发行包与 SHA-256 校验值

- **Windows x64 安装包**：`AI Hub_1.0.0_x64-setup.exe`（`3.49 MB`）
  - SHA-256：`E42C08D301815060EDD184CB3DCEBB67F68DAE47AA4E0205F95946FD937DAD68`
- **独立可执行程序**：`ai-hub.exe` / `AI Hub (智匣).exe`（`13.46 MB`）
  - SHA-256：`8904826AC23B39006E324B100E17713F6609125B3FB9BDBF1146669EF1A488CD`

---

## 快速开发与构建

- **环境要求**：Windows 10 / 11 x64、Node.js 20+、Rust Stable (`x86_64-pc-windows-msvc`)、Visual Studio C++ Build Tools、WebView2 Runtime。
- **一键开发启动**：双击或运行 `scripts\dev.bat`（内部调用 `scripts\dev.ps1`）
- **一键测试与打包**：双击或运行 `scripts\build.bat`（内部调用 `scripts\build.ps1`，自动运行 `cargo test` 并输出 EXE 与 NSIS 安装包）

---

## 完整文档索引

- [中文使用说明](docs/USER_GUIDE_CN.md)
- [项目架构说明](docs/ARCHITECTURE.md)
- [数据库结构说明（12 表与迁移机制）](docs/DATABASE.md)
- [安全与隐私说明](docs/SECURITY_AND_PRIVACY.md)
- [网络请求清单](docs/NETWORK_REQUESTS.md)
- [实际测试与性能验收报告](docs/TEST_REPORT.md)
- [第三方依赖及许可证清单](docs/THIRD_PARTY_LICENSES.md)
