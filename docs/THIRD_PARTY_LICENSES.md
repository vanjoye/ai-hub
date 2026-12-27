# 第三方依赖及开源许可证清单 (THIRD_PARTY_LICENSES.md)

本项目 **AI Hub（智匣）V1.0** 为自主设计与编码实现，功能体验设计上参考了开源多账号管理工具思路（包括 `ldjx7/multi-agent-account-manager` 的多账号集中管理概念），未复制任何第三方受保护品牌、Logo 或专有视觉素材。

项目所使用的全部前端与 Rust 第三方开源库及其许可证如下：

## 一、Rust 后端核心依赖 (`src-tauri/Cargo.toml`)

| Crate 名称 | 锁定版本范围 | 开源许可证 | 用途说明 |
| --- | --- | --- | --- |
| `tauri` | `2.2.x` (2.13.1) | Apache-2.0 OR MIT | 跨平台轻量桌面应用运行时与系统托盘 (`tray-icon`) |
| `tauri-build` | `2.0.x` (2.8.1) | Apache-2.0 OR MIT | Tauri 构建期资源与清单生成 |
| `serde` / `serde_json` | `1.0.x` | Apache-2.0 OR MIT | 前后端结构化数据序列化与反序列化 |
| `rusqlite` (bundled) | `0.32.1` | MIT (SQLite 引擎为 Public Domain) | 本地嵌入式 SQLite 数据库访问与参数化查询 |
| `reqwest` | `0.12.28` | Apache-2.0 OR MIT | 用户手动触发的 HTTP/HTTPS/SOCKS5 代理连通性检测（使用 Windows 原生 Schannel TLS） |
| `tokio` | `1.42+` | MIT | 异步任务调度运行时 |
| `uuid` | `1.11+` | Apache-2.0 OR MIT | 生成账号主键与独立浏览器目录 UUID v4 |
| `chrono` | `0.4.x` | Apache-2.0 OR MIT | 本地时区日期时间格式化与订阅到期天数计算 |
| `base64` | `0.22.1` | Apache-2.0 OR MIT | Windows DPAPI 加密二进制块 Base64 编码存储 |
| `url` | `2.5.x` | Apache-2.0 OR MIT | 标准 URL 解析与危险协议安全拦截 |

## 二、前端核心依赖 (`package.json`)

| 包名称 | 版本 | 开源许可证 | 用途说明 |
| --- | --- | --- | --- |
| `react` / `react-dom` | `18.3.1` | MIT | 用户界面渲染框架 |
| `@tauri-apps/api` | `2.2.0` | Apache-2.0 OR MIT | Tauri 前端受限 IPC 通信桥接 |
| `@tauri-apps/cli` | `2.2.0` | Apache-2.0 OR MIT | Tauri 桌面构建与 NSIS 打包 CLI |
| `zustand` | `5.0.2` | MIT | 轻量前端集中状态管理 |
| `lucide-react` | `0.468.0` | ISC | 统一线性矢量图标库 |
| `tailwindcss` | `3.4.17` | MIT | 原子化样式与 Flexoki 主题令牌构建 |
| `clsx` / `tailwind-merge` | `2.1.1` / `2.6.0` | MIT | shadcn/ui 风格组件类名合并工具 |
| `vite` / `@vitejs/plugin-react` | `6.0.5` / `4.3.4` | MIT | 前端快速构建打包工具 |
| `typescript` | `5.6.3` | Apache-2.0 | 静态类型检查 |

## 三、配色灵感致谢
- 界面色彩体系遵循 Steph Ango 开源发布的 **Flexoki** 暖色纸墨配色方案（MIT License）。
