# AI Hub（智匣）开发任务清单 (TASKS.md)

## V1.0 基础隔离工作台（已完成）
- [x] Tauri 2 + Rust + React + Tailwind CSS + Zustand + SQLite 12 表架构
- [x] Lexoki / Flexoki 浅色、深色、跟随系统三态主题及 210px 可折叠导航栏
- [x] Edge / Chrome 独立 UUID 目录隔离、跨重启运行态识别、多窗口并排与安全关闭
- [x] 独立网络代理配置、Windows DPAPI 加密、手动出口 IP 检测
- [x] 订阅到期提醒、诚实额度接口、变量模板提示词库、系统托盘与脱敏备份恢复

## V1.1 多启动方式增量升级（已完成）
- [x] 开发前完整备份 V1.0 源码、实时数据库 `aihub.db` 与安装包至 `D:\AIHub-Release\v1.0-backup\`
- [x] SQLite V1 → V2 无损迁移：`accounts.launch_mode` / `custom_exe_path`、新增 `desktop_clients` 表
- [x] 平台升级：新增 `Antigravity`，区分 `WorkBuddy 国内版` 与 `WorkBuddy AI`
- [x] 保留 Mihomo Party 双订阅 `17901` / `17902` 端口与绑定关系，优化展示名称为 `ChatGPT 专用线路` / `Gemini 专用线路`
- [x] 五种启动方式与动态界面（官方桌面客户端 / 独立浏览器窗口 / App 应用窗口 / 默认浏览器标签页 / 自定义 EXE）
- [x] 本机桌面客户端自动检测（开始菜单 / StartApps / Store Appx / 卸载注册表 / 常用目录）+ 手动关联 + 重新检测
- [x] 账号列表与工作台「打开 ▾」分体式按钮（临时启动不覆盖默认设置）与启动方式标签
- [x] 桌面客户端与自定义程序防重复启动、最小化恢复与窗口前置激活
- [x] 9 项 Rust 单元与迁移测试 + 已安装客户端实测 + V1.1 EXE 与 NSIS 安装包打包
