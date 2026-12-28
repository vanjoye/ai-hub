use std::path::PathBuf;
use url::Url;
use uuid::Uuid;

/// Strictly allow only valid HTTP / HTTPS URLs without embedded credentials.
/// Rejects `javascript:`, `file:`, `data:`, `vbscript:`, `chrome:`, `edge:`, etc.
pub fn validate_http_url(raw: &str, require_https_default: bool) -> Result<String, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("网址不能为空".to_string());
    }

    let parsed = Url::parse(trimmed).map_err(|_| "网址格式无效，请输入完整的 https:// 网址".to_string())?;
    let scheme = parsed.scheme().to_ascii_lowercase();

    match scheme.as_str() {
        "https" => {}
        "http" => {
            if require_https_default {
                // Allow localhost / 127.0.0.1 over HTTP for local simulated test servers; warn or allow explicit http
            }
        }
        other => {
            return Err(format!(
                "安全拦截：禁止使用危险或非网页协议 `{}:`，仅允许 HTTPS / HTTP 网址",
                other
            ));
        }
    }

    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err("安全拦截：网址中禁止包含账号或密码字段".to_string());
    }

    if parsed.host_str().unwrap_or("").trim().is_empty() {
        return Err("网址缺少有效的主机域名".to_string());
    }

    Ok(parsed.to_string())
}

/// Validate a user-supplied browser executable path (must exist, be a regular `.exe` file,
/// and belong to an expected Chromium browser executable name to prevent arbitrary command execution).
pub fn validate_browser_executable(raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("浏览器路径不能为空".to_string());
    }
    if trimmed.contains("..") {
        return Err("安全拦截：路径中禁止包含相对上级目录 `..`".to_string());
    }

    let p = PathBuf::from(trimmed);
    if !p.exists() || !p.is_file() {
        return Err(format!("未找到指定的浏览器可执行文件: {}", trimmed));
    }

    let file_name = p
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if !file_name.ends_with(".exe") {
        return Err("浏览器路径必须指向有效的 Windows .exe 可执行文件".to_string());
    }

    let allowed_names = ["msedge.exe", "chrome.exe", "chromium.exe", "brave.exe"];
    if !allowed_names.contains(&file_name.as_str()) {
        return Err(format!(
            "安全校验未通过：仅允许指定正版 Edge / Chrome 可执行程序 (msedge.exe / chrome.exe)，当前文件名为 {}",
            file_name
        ));
    }

    Ok(p)
}

/// Validate a user-selected local desktop application executable (`.exe`).
/// Strictly rejects shell/script interpreters to prevent arbitrary command execution.
pub fn validate_local_application_exe(raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("程序路径不能为空".to_string());
    }
    if trimmed.contains("..") {
        return Err("安全拦截：路径中禁止包含相对上级目录 `..`".to_string());
    }

    let p = PathBuf::from(trimmed);
    if !p.is_absolute() {
        return Err("请指定完整的绝对磁盘路径（例如 D:\\App\\client.exe）".to_string());
    }
    if !p.exists() || !p.is_file() {
        return Err(format!("未找到指定的本地程序文件: {}", trimmed));
    }

    let file_name = p
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if !file_name.ends_with(".exe") {
        return Err("仅允许选择 Windows .exe 应用程序".to_string());
    }

    let forbidden_interpreters = [
        "cmd.exe",
        "powershell.exe",
        "pwsh.exe",
        "wscript.exe",
        "cscript.exe",
        "mshta.exe",
        "rundll32.exe",
        "regsvr32.exe",
        "bash.exe",
        "wsl.exe",
        "conhost.exe",
    ];
    if forbidden_interpreters.contains(&file_name.as_str()) {
        return Err(format!(
            "安全拦截：禁止关联系统脚本或命令行解释器 ({})",
            file_name
        ));
    }

    Ok(p)
}

/// Validate that a profile directory identifier is a canonical UUID v4/hex string (prevents path traversal).
pub fn validate_profile_uuid(raw: &str) -> Result<String, String> {
    let parsed = Uuid::parse_str(raw.trim())
        .map_err(|_| format!("非法的隔离环境 UUID 标识符: {}", raw))?;
    Ok(parsed.to_string())
}

/// Validate that a data root directory path is safe and not pointing inside a user's default browser User Data dir.
pub fn validate_data_root_path(raw: &str) -> Result<PathBuf, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("数据目录路径不能为空".to_string());
    }
    if trimmed.contains("..") {
        return Err("路径中禁止包含 `..`".to_string());
    }
    let lower = trimmed.replace('/', "\\").to_ascii_lowercase();
    if lower.contains("microsoft\\edge\\user data") || lower.contains("google\\chrome\\user data") {
        return Err("安全拦截：严禁使用用户日常浏览器的默认 User Data 数据目录！".to_string());
    }
    let p = PathBuf::from(trimmed);
    if !p.is_absolute() {
        return Err("请填写完整的绝对磁盘路径（例如 D:\\AIHub）".to_string());
    }
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reject_dangerous_protocols() {
        assert!(validate_http_url("javascript:alert(1)", true).is_err());
        assert!(validate_http_url("file:///C:/Windows/System32/cmd.exe", true).is_err());
        assert!(validate_http_url("data:text/html,<h1>x</h1>", true).is_err());
        assert!(validate_http_url("https://user:pass@chatgpt.com", true).is_err());
        assert!(validate_http_url("https://chatgpt.com/", true).is_ok());
        assert!(validate_http_url("http://127.0.0.1:18923/test", true).is_ok());
    }

    #[test]
    fn test_reject_daily_browser_userdata_and_traversal() {
        assert!(validate_data_root_path(r"C:\Users\Admin\AppData\Local\Microsoft\Edge\User Data").is_err());
        assert!(validate_data_root_path(r"C:\Users\Admin\AppData\Local\Google\Chrome\User Data").is_err());
        assert!(validate_data_root_path(r"D:\AIHub\..\System").is_err());
        assert!(validate_data_root_path(r"D:\AIHub").is_ok());
    }

    #[test]
    fn test_validate_uuid() {
        let id = Uuid::new_v4().to_string();
        assert!(validate_profile_uuid(&id).is_ok());
        assert!(validate_profile_uuid("../../../etc/passwd").is_err());
    }

    #[test]
    fn test_validate_local_application_exe() {
        assert!(validate_local_application_exe(r"C:\Windows\System32\cmd.exe").is_err());
        assert!(validate_local_application_exe(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe").is_err());
        assert!(validate_local_application_exe(r"relative\app.exe").is_err());
        assert!(validate_local_application_exe(r"C:\NonExistent\app.exe").is_err());
        assert!(validate_local_application_exe(r"C:\Windows\notepad.exe").is_ok());
    }
}
