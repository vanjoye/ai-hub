use chrono::Local;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

/// Automatically redact query strings, embedded credentials, DPAPI blobs, and sensitive tokens.
pub fn sanitize_log_message(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for token in input.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&sanitize_token(token));
    }
    if out.len() > 1000 {
        out.truncate(1000);
        out.push_str("...[TRUNCATED]");
    }
    out
}

fn sanitize_token(token: &str) -> String {
    let lower = token.to_ascii_lowercase();
    if lower.starts_with("dpapi:") {
        return "dpapi:[REDACTED]".to_string();
    }
    for key in ["password=", "passwd=", "pwd=", "token=", "cookie=", "secret=", "authorization="] {
        if lower.contains(key) {
            if let Some((prefix, _)) = token.split_once('=') {
                return format!("{}=[REDACTED]", prefix);
            }
            return "[REDACTED]".to_string();
        }
    }
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("socks5://") {
        // Strip user:pass@ and ?query#fragment
        let (scheme, rest) = token.split_once("://").unwrap_or(("", token));
        let host_and_path = if let Some((_, after_at)) = rest.split_once('@') {
            format!("[REDACTED]@{}", after_at)
        } else {
            rest.to_string()
        };
        let without_query = if let Some((base, _)) = host_and_path.split_once('?') {
            format!("{}?[REDACTED]", base)
        } else if let Some((base, _)) = host_and_path.split_once('#') {
            format!("{}#[REDACTED]", base)
        } else {
            host_and_path
        };
        return format!("{}://{}", scheme, without_query);
    }
    token.to_string()
}

pub fn write_app_log(data_root: &Path, level: &str, message: &str) {
    let logs_dir = data_root.join("logs");
    if fs::create_dir_all(&logs_dir).is_err() {
        return;
    }
    let log_file = logs_dir.join("aihub.log");
    let sanitized = sanitize_log_message(message);
    let ts = Local::now().format("%Y-%m-%d %H:%M:%S");
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(log_file) {
        let _ = writeln!(file, "[{}] [{}] {}", ts, level, sanitized);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_log_desensitization() {
        let raw = "Testing proxy http://alice:supersecret@127.0.0.1:7890 and url https://chatgpt.com/c/123?token=abcdef password=my_pwd dpapi:QUJDREVGRw==";
        let clean = sanitize_log_message(raw);
        assert!(!clean.contains("supersecret"));
        assert!(!clean.contains("abcdef"));
        assert!(!clean.contains("my_pwd"));
        assert!(!clean.contains("QUJDREVGRw=="));
        assert!(clean.contains("[REDACTED]"));
    }
}
