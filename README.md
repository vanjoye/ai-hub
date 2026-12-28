# AI Hub · 智匣 V1.1

> 完全本地运行的 Windows AI 多账号与多启动方式管理桌面工作台（Tauri 2 + Rust + React + Lexoki/Flexoki 视觉体系）

## V1.1 核心能力

1. **五种启动方式自由切换**：
   - **官方桌面客户端**：自动识别本机已安装的官方客户端（ChatGPT Store 版、Gemini、Antigravity、豆包、DeepSeek Harness、WorkBuddy 国内版、WorkBuddy AI），未检测到时支持手动关联 `.exe`。
   - **独立浏览器窗口 / App 应用窗口**：为每个账号绑定独立 UUID `profiles/<UUID>` 与独立代理线路（不接触日常浏览器数据目录）。
   - **默认浏览器标签页**：通过 Windows 默认浏览器快速打开（明确提示共享默认浏览器登录态）。
   - **自定义 EXE 程序**：支持经路径与安全校验的本地 `.exe` 应用程序启动（严禁执行脚本解释器或任意 Shell 命令）。
2. **分体式「打开 ▾」按钮与防重复启动**：
   - 主按钮按账号默认方式启动；下拉菜单支持临时以任意方式打开，不修改默认设置。
   - 启动前自动探测运行态，已运行则恢复最小化窗口并切换至前台，绝不误关其他应用。
3. **保留 Mihomo Party 双订阅分流与 V1.0 全部安全特性**：
   - `127.0.0.1:17901`（ChatGPT 专用线路）与 `127.0.0.1:17902`（Gemini 专用线路）完整保留。
   - 本地 SQLite 存储、Windows DPAPI 代理密码加密、零遥测零上报、脱敏备份恢复。

---

## V1.1 发行包与 SHA-256 校验值

- **Windows x64 安装包**：`AI Hub_1.1.0_x64-setup.exe`（`3.54 MB`）
  - SHA-256：`B243D45CC1A9C49AB181CA844817E880924A3237AAC1C0109FC251227799465E`
- **独立可执行程序**：`ai-hub.exe` / `AI Hub (智匣).exe` / `AI Hub (智匣) V1.1.exe`（`13.75 MB`）
  - SHA-256：`5E3C49B3A7126994B238EC7718AD4F337FFB7C416ABCF1FB9E4B834440FD758B`

---

## 快速开发与构建

- **一键开发启动**：`scripts\dev.bat`
- **一键测试与打包**：`scripts\build.bat`

## 文档索引

- [中文使用说明](docs/USER_GUIDE_CN.md)
- [项目架构说明](docs/ARCHITECTURE.md)
- [数据库结构说明](docs/DATABASE.md)
- [安全与隐私说明](docs/SECURITY_AND_PRIVACY.md)
- [网络请求清单](docs/NETWORK_REQUESTS.md)
- [实际测试与性能验收报告](docs/TEST_REPORT.md)
- [第三方依赖及许可证清单](docs/THIRD_PARTY_LICENSES.md)
