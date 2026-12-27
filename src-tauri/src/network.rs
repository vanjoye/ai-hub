use crate::db::Database;
use crate::models::{IpTestResultDto, ProxyConfigDto};
use crate::validation::validate_http_url;
use reqwest::{Client, Proxy};
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::time::{Duration, Instant};

const CREATE_NO_WINDOW: u32 = 0x08000000;

const SCOPE_DISCLAIMER: &str =
    "注：此结果为管理器后台通过对应网络通道发起的连通性测试结果；实际网页流量分流请以独立浏览器窗口内访问效果为准。";

pub fn read_windows_system_proxy() -> Option<String> {
    let output = Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let mut enabled = false;
    let mut server = String::new();

    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("ProxyEnable") && trimmed.ends_with("0x1") {
            enabled = true;
        } else if trimmed.starts_with("ProxyServer") {
            if let Some(val) = trimmed.split_whitespace().last() {
                server = val.trim().to_string();
            }
        }
    }

    if enabled && !server.is_empty() {
        if server.contains("://") {
            Some(server)
        } else if let Some(first_part) = server.split(';').next() {
            if let Some((_, addr)) = first_part.split_once('=') {
                Some(format!("http://{}", addr))
            } else {
                Some(format!("http://{}", first_part))
            }
        } else {
            Some(format!("http://{}", server))
        }
    } else {
        None
    }
}

/// Build browser `--proxy-server` flag value ONLY for unauthenticated proxies.
/// Explicitly rejects authenticated proxies so credentials are NEVER leaked onto process CLI arguments (Section 8).
pub fn build_browser_proxy_flag(px: &ProxyConfigDto) -> Result<Option<String>, String> {
    if px.browser_auth_unsupported {
        return Err(format!(
            "代理「{}」包含用户名或密码认证：为防止凭证在进程参数中明文泄露，当前版本暂不支持浏览器直连认证代理，请改用本地无认证分流端口（如 127.0.0.1:7890）",
            px.name
        ));
    }
    let scheme = px.proxy_type.trim().to_ascii_lowercase();
    match scheme.as_str() {
        "direct" => Ok(None),
        "http" | "https" | "socks5" => {
            Ok(Some(format!("{}://{}:{}", scheme, px.host.trim(), px.port)))
        }
        other => Err(format!("不支持的代理协议: {}", other)),
    }
}

/// Execute manual user-triggered IP & proxy connectivity check.
/// Never silently falls back to direct mode when a proxy fails (Section 8).
pub async fn run_manual_ip_test(
    network_mode: &str, // "system" | "direct" | "proxy"
    proxy_tuple: Option<(ProxyConfigDto, String)>,
    check_url_raw: &str,
) -> Result<IpTestResultDto, String> {
    let check_url = validate_http_url(check_url_raw, false)?;

    let mut builder = Client::builder()
        .timeout(Duration::from_secs(8))
        .user_agent("AIHub-Local-NetworkCheck/1.0");

    let channel_summary = match network_mode {
        "direct" => {
            builder = builder.no_proxy();
            "直连模式 (不经过任何代理)".to_string()
        }
        "system" => match read_windows_system_proxy() {
            Some(sys_px) => {
                let p = Proxy::all(&sys_px)
                    .map_err(|e| format!("系统代理地址格式异常 ({}): {}", sys_px, e))?;
                builder = builder.proxy(p);
                format!("Windows 系统默认代理 ({})", sys_px)
            }
            None => {
                builder = builder.no_proxy();
                "系统默认网络 (当前系统未开启全局代理)".to_string()
            }
        },
        "proxy" => {
            let (px, plain_pwd) =
                proxy_tuple.ok_or_else(|| "未找到该账号绑定的代理配置，请重新选择网络".to_string())?;
            if px.proxy_type == "direct" {
                builder = builder.no_proxy();
                format!("{} (直连)", px.name)
            } else {
                let raw_url = format!("{}://{}:{}", px.proxy_type, px.host.trim(), px.port);
                let mut p = Proxy::all(&raw_url)
                    .map_err(|e| format!("代理配置地址无效 ({}): {}", raw_url, e))?;
                if !px.username.trim().is_empty() || !plain_pwd.is_empty() {
                    p = p.basic_auth(px.username.trim(), &plain_pwd);
                }
                builder = builder.proxy(p);
                format!("{} ({}://{}:{})", px.name, px.proxy_type, px.host, px.port)
            }
        }
        other => return Err(format!("未知的网络模式: {}", other)),
    };

    let client = builder
        .build()
        .map_err(|e| format!("创建网络检测客户端失败: {}", e))?;

    let start = Instant::now();
    let resp = client.get(&check_url).send().await.map_err(|e| {
        format!(
            "网络连通性检测失败（通道: {}，未静默切换直连）：请确认对应代理端口或网络可用。原因: {}",
            channel_summary, e
        )
    })?;

    if !resp.status().is_success() {
        return Err(format!(
            "检测服务返回异常 HTTP 状态码 {}（通道: {}）",
            resp.status(),
            channel_summary
        ));
    }

    let latency_ms = start.elapsed().as_millis() as u64;
    let body_text = resp
        .text()
        .await
        .map_err(|e| format!("读取检测响应失败: {}", e))?;

    // Parse common GeoIP JSON schemas (ipwho.is, ip.sb, ip-api.com, ipinfo.io) or plain-text IP
    let (ip, region, isp) = if let Ok(json) = serde_json::from_str::<serde_json::Value>(&body_text) {
        if let Some(false) = json.get("success").and_then(|v| v.as_bool()) {
            let msg = json
                .get("message")
                .and_then(|v| v.as_str())
                .unwrap_or("第三方 IP 服务拒绝查询");
            return Err(format!("IP 检测服务返回错误: {}", msg));
        }

        let ip_str = json
            .get("ip")
            .or_else(|| json.get("query"))
            .or_else(|| json.get("origin"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();

        let country = json.get("country").and_then(|v| v.as_str()).unwrap_or("");
        let reg = json
            .get("region")
            .or_else(|| json.get("regionName"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let city = json.get("city").and_then(|v| v.as_str()).unwrap_or("");
        let isp_str = json
            .get("connection")
            .and_then(|c| c.get("isp").or_else(|| c.get("org")))
            .or_else(|| json.get("isp"))
            .or_else(|| json.get("org"))
            .or_else(|| json.get("organization"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let region_joined = [country, reg, city]
            .into_iter()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");

        (
            ip_str,
            if region_joined.is_empty() {
                "未知地区".to_string()
            } else {
                region_joined
            },
            isp_str,
        )
    } else {
        let plain = body_text.trim().lines().next().unwrap_or("").trim().to_string();
        (plain, "自定义纯文本检测源".to_string(), String::new())
    };

    if ip.is_empty() {
        return Err("检测接口未返回有效 IP 字段，请检查自定义检测地址是否返回 JSON (含 ip 字段) 或纯文本 IP".to_string());
    }

    Ok(IpTestResultDto {
        ip,
        region,
        isp,
        latency_ms,
        check_service_url: check_url,
        channel_summary,
        scope_notice: SCOPE_DISCLAIMER.to_string(),
    })
}

pub async fn check_proxy_by_id(db: &Database, proxy_id: &str) -> Result<IpTestResultDto, String> {
    let settings = db.get_settings_map()?;
    let check_url = settings
        .get("ip_check_url")
        .cloned()
        .unwrap_or_else(|| "https://ipwho.is/?lang=zh-CN".to_string());
    let tuple = db.get_proxy_secret_tuple(proxy_id)?;
    let res = run_manual_ip_test("proxy", Some(tuple), &check_url).await?;
    let _ = db.update_proxy_test_result(proxy_id, &res.ip, &res.region, res.latency_ms);
    Ok(res)
}
