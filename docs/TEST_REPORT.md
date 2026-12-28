# AI Hub（智匣）V1.1 实际测试与验收报告 (TEST_REPORT.md)

- **测试日期**：2026-12-28
- **测试平台**：Windows x64 (Node.js v26.15.0 / Rust 1.101.0 MSVC / WebView2 159.0.4402.78 / Edge & Chrome)
- **构建产物**：`ai-hub.exe` (`13.75 MB`)、`AI Hub_1.1.0_x64-setup.exe` (`3.54 MB`)

---

## 一、自动化单元与数据库迁移测试 (`cargo test`)

共 9 项核心测试，耗时 `0.27s`，全部通过 (**9 passed, 0 failed**)：

1. `db::tests::test_v1_to_v2_migration_preserves_accounts_and_proxies`：**通过** — 验证 V1→V2 迁移完整保留账号 ID、UUID、代理 ID/端口，正确回填 `launch_mode`，优化 `17901`/`17902` 名称，并新增 `Antigravity` 与 `WorkBuddy AI`。
2. `validation::tests::test_validate_local_application_exe`：**通过** — 验证合法 `.exe` 放行，拦截 `cmd.exe`、`powershell.exe` 等系统脚本解释器及相对路径。
3. 其余 7 项 V1.0 核心测试（12 表结构、DPAPI 加解密、危险协议拦截、日常浏览器路径防护、UUID 校验、日志脱敏、备份剔除密码）：**全部通过**。

---

## 二、实时数据库 V1 → V2 迁移实机核验 (`D:\AIHub\database\aihub.db`)

- **Schema 版本**：`2`
- **既有账号保留**：原有 **8 个账号** 100% 保留原 `id`、`browser`、`window_mode`、`proxy_config_id` 与 `launch_mode` 回填（3 个 `browser_app`、5 个 `browser_isolated`）。
- **Mihomo Party 线路保留**：
  - `127.0.0.1:17901` → 优化为 `ChatGPT 专用线路`（原配置 ID `px-2cdc0a7b06174bcb8cdcc0d1027b8755` 不变）
  - `127.0.0.1:17902` → 优化为 `Gemini 专用线路`（原配置 ID `px-60b41c4d3cca448a89770fdb9da4e36f` 不变）
- **新增平台**：`WorkBuddy 国内版`、`WorkBuddy AI`、`Antigravity` 已就绪。

---

## 三、桌面客户端识别与实机启动测试结果

| 平台 | 检测状态 | 检测到的真实标识/路径 | 启动 / 窗口激活 / 最小化恢复实测 |
| --- | --- | --- | --- |
| **Antigravity** | **已检测** (`exe`) | `C:\Users\Administrator\AppData\Local\Programs\antigravity\Antigravity.exe` (`electron.app.Antigravity`) | **已验证识别运行态**（保留用户当前运行窗口未强关） |
| **ChatGPT** | **已检测** (`aumid`) | `OpenAI.Codex_2p2nqsd0c76g0!App` | **已验证识别运行态**（保留当前运行实例） |
| **Google Gemini** | **已检测** (`exe`) | `C:\Users\Administrator\AppData\Local\Google\Gemini\Gemini.exe` | **已通过**：启动、窗口探测、最小化与恢复置顶均通过 |
| **DeepSeek Harness** | **已检测** (`exe`) | `D:\Program Files\deepseekHARNESS\DeepSeek Harness.exe` | **已通过**：启动、防重复进程识别、最小化与恢复置顶均通过 |
| **豆包** | **已检测** (`exe`) | `D:\豆包\Doubao\Doubao.exe` (`Doubao.ChatApp`) | **已通过**：UTF-8 路径识别、启动、最小化与恢复置顶均通过 |
| **WorkBuddy 国内版** | **已检测** (`exe`) | `D:\workbuddy国内版\WorkBuddy.exe` (`WorkBuddy.WorkBuddy`) | **已通过启动**（窗口冷启动超过 9 秒采样窗口，窗口激活标记为部分验证） |
| **WorkBuddy AI** | **已检测** (`exe`) | `D:\workbuddy\WorkBuddyAI\WorkBuddyAI.exe` (`WorkBuddy.WorkBuddyAI`) | **已通过启动**（窗口冷启动超过 9 秒采样窗口，窗口激活标记为部分验证） |
| **Claude / Muse / Cue / Grok / Kimi / 通义千问 / 腾讯元宝** | **未检测到** (`not_detected`) | 本机未安装对应官方 Windows 客户端 | **未验证**（支持在界面中手动关联本地 `.exe`） |

---

## 四、V1.1 校验值 (`SHA256SUMS.txt`)

- `AI Hub_1.1.0_x64-setup.exe`：`B243D45CC1A9C49AB181CA844817E880924A3237AAC1C0109FC251227799465E`
- `ai-hub.exe` / `AI Hub (智匣).exe`：`5E3C49B3A7126994B238EC7718AD4F337FFB7C416ABCF1FB9E4B834440FD758B`
