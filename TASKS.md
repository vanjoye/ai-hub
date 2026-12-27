# AI Hub（智匣）V1.0 开发任务清单 (TASKS.md)

## 阶段一：环境检查、项目架构、12表数据库与基础 UI
- [x] 检查 Windows 开发环境（Node.js v26.15.0、Rust 1.101.0、Cargo、WebView2 159.0、VS C++ Build Tools 14.44、Edge/Chrome）
- [x] 初始化 Tauri 2 + React + TypeScript + Vite + Tailwind CSS + shadcn/ui 风格组件 + Zustand + Lucide 项目结构
- [x] 实现 SQLite 12 张核心数据表及版本迁移机制（`platforms`, `accounts`, `account_groups`, `tags`, `account_tags`, `proxy_configs`, `subscriptions`, `usage_records`, `prompts`, `prompt_categories`, `launch_history`, `settings`）
- [x] 实现 Lexoki / Flexoki 主题系统（浅色 / 深色 / 跟随系统）及 210px 可折叠左侧导航栏布局
- [x] 实现工作台首页与账号增删改查、归档/恢复、拖拽排序、批量归档、列表/卡片视图切换

## 阶段二：浏览器独立环境隔离与窗口控制
- [x] 为每个账号生成独立 UUID 及 `<DataRoot>/profiles/<UUID>/` 数据目录（严格隔离日常浏览器）
- [x] 自动检测 Edge / Chrome 并支持手动指定与校验可执行文件路径
- [x] 支持普通独立浏览器窗口与 `--app` 应用模式启动（独立参数数组、零危险启动参数）
- [x] 基于 Chromium `lockfile` 独占锁与进程命令行扫描实现跨重启运行状态识别
- [x] 实现重复点击优先激活已存在窗口（Win32 `HWND` 置顶还原）与单账号安全关闭（`WM_CLOSE`）

## 阶段三：网络配置管理与手动 IP 检测
- [x] 实现 5 种网络模式（系统默认 / 直连 / HTTP / HTTPS / SOCKS5）及本地多端口分流管理
- [x] 使用 Windows DPAPI 加密保存代理密码，标记并拦截浏览器不支持的认证代理密码入参
- [x] 实现用户主动触发的代理连通性、出口 IP、地区与延迟检测（支持自定义检测地址，区分后台检测与浏览器实际出口，失败显式报错不静默回退直连）

## 阶段四：额度订阅、变量提示词库、系统托盘与快捷方式
- [x] 实现订阅周期、7天/3天/当天到期提醒、手动额度记录与阶段二 `UsageProvider` 扩展接口
- [x] 实现 8 大内置分类 + 自定义分类提示词库、`{{变量}}` 弹窗填充生成、JSON 导入导出
- [x] 实现系统托盘菜单（显示主界面、最近使用、收藏账号、运行中账号、退出方式选择弹窗）及窗口尺寸记忆
- [x] 实现桌面快捷方式创建（`--launch <UUID>`）与脱敏备份/恢复

## 阶段五：安全审计、测试验收、性能优化与打包交付
- [x] 完成 7 项 Rust 核心模块单元与安全边界测试及多目录浏览器隔离实测
- [x] 实测冷启动耗时（230 ms）、空闲内存（30.43 MB）与空闲 CPU 占用（0.000%），记录真实数据
- [x] 生成 Windows x64 可执行程序（`13.46 MB`）与 NSIS 安装包（`AI Hub_1.0.0_x64-setup.exe`，`3.49 MB`），计算 SHA-256 校验值
- [x] 完整输出全部 14 项交付物文档与一键开发/构建脚本
