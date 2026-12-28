use crate::usage::UsageSnapshot;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformDto {
    pub platform_id: String,
    pub platform_name: String,
    pub official_url: String,
    pub icon: String,
    pub color: String,
    pub category: String,
    pub sort_order: i64,
    pub enabled: bool,
    pub is_builtin: bool,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformInput {
    pub platform_id: Option<String>,
    pub platform_name: String,
    pub official_url: String,
    pub icon: String,
    pub color: String,
    pub category: String,
    pub sort_order: Option<i64>,
    pub enabled: bool,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupDto {
    pub id: String,
    pub name: String,
    pub color: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagDto {
    pub id: String,
    pub name: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyConfigDto {
    pub id: String,
    pub name: String,
    pub proxy_type: String, // "direct" | "http" | "https" | "socks5"
    pub host: String,
    pub port: u16,
    pub username: String,
    pub has_password: bool,
    pub browser_auth_unsupported: bool,
    pub notes: String,
    pub last_ip: String,
    pub last_region: String,
    pub last_latency_ms: Option<i64>,
    pub last_checked_at: String,
    pub sort_order: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyConfigInput {
    pub id: Option<String>,
    pub name: String,
    pub proxy_type: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    /// Empty string keeps existing password if `keep_existing_password` is true; otherwise updates/clears via DPAPI.
    pub password: String,
    pub keep_existing_password: bool,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SubscriptionDto {
    pub plan_type: String,
    pub start_date: String,
    pub expire_date: String,
    pub custom_reset_time: String,
    pub days_remaining: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopClientDto {
    pub platform_id: String,
    pub client_name: String,
    pub install_status: String, // "detected" | "manual" | "not_detected"
    pub launch_kind: String,    // "exe" | "aumid" | "none"
    pub exe_path: String,
    pub app_id: String,
    pub detection_source: String,
    pub manual_override: bool,
    pub multi_instance_supported: bool,
    pub is_running: bool,
    pub last_checked_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountDto {
    pub id: String,
    pub platform_id: String,
    pub platform_name: String,
    pub platform_icon: String,
    pub platform_color: String,
    pub nickname: String,
    pub notes: String,
    pub email: String,
    pub group_id: String,
    pub group_name: String,
    pub tags: Vec<TagDto>,
    #[serde(default = "default_launch_mode")]
    pub launch_mode: String, // "desktop_client" | "browser_isolated" | "browser_app" | "default_browser" | "custom_exe"
    #[serde(default)]
    pub custom_exe_path: String,
    pub browser: String,     // "edge" | "chrome"
    pub window_mode: String, // "standard" | "app"
    pub network_mode: String, // "system" | "direct" | "proxy"
    pub proxy_config_id: String,
    pub network_label: String,
    pub proxy_auth_unsupported: bool,
    pub custom_url: String,
    pub effective_url: String,
    pub is_favorite: bool,
    pub is_pinned: bool,
    pub is_archived: bool,
    pub sort_order: i64,
    pub profile_uuid: String,
    pub subscription: SubscriptionDto,
    pub usage: UsageSnapshot,
    pub last_launched_at: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountInput {
    pub id: Option<String>,
    pub platform_id: String,
    pub nickname: String,
    pub notes: String,
    pub email: String,
    pub group_id: String,
    pub tag_names: Vec<String>,
    pub plan_type: String,
    pub start_date: String,
    pub expire_date: String,
    pub custom_reset_time: String,
    pub quota_status: String, // "known" | "unknown" | "unsupported" | "manual_needed"
    pub quota_text: String,
    #[serde(default = "default_launch_mode")]
    pub launch_mode: String, // "desktop_client" | "browser_isolated" | "browser_app" | "default_browser" | "custom_exe"
    #[serde(default)]
    pub custom_exe_path: String,
    pub browser: String,
    pub window_mode: String,
    pub network_mode: String, // "system" | "direct" | "proxy"
    pub proxy_config_id: String,
    pub custom_url: String,
    pub is_favorite: bool,
    pub is_pinned: bool,
}

fn default_launch_mode() -> String {
    "browser_isolated".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountRuntimeDto {
    pub id: String,
    pub is_running: bool,
    pub profile_dir: String,
    pub profile_initialized: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptCategoryDto {
    pub id: String,
    pub name: String,
    pub sort_order: i64,
    pub is_builtin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptDto {
    pub id: String,
    pub category_id: String,
    pub category_name: String,
    pub title: String,
    pub content: String,
    pub tags: Vec<String>,
    pub is_favorite: bool,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptInput {
    pub id: Option<String>,
    pub category_id: String,
    pub title: String,
    pub content: String,
    pub tags: Vec<String>,
    pub is_favorite: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchHistoryDto {
    pub id: String,
    pub account_id: String,
    pub account_nickname: String,
    pub platform_name: String,
    pub browser: String,
    pub window_mode: String,
    pub network_label: String,
    pub action_type: String,
    pub launched_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemOverviewDto {
    pub detected_edge_path: Option<String>,
    pub detected_chrome_path: Option<String>,
    pub effective_edge_path: Option<String>,
    pub effective_chrome_path: Option<String>,
    pub data_root: String,
    pub dpapi_ready: bool,
    pub schema_version: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IpTestResultDto {
    pub ip: String,
    pub region: String,
    pub isp: String,
    pub latency_ms: u64,
    pub check_service_url: String,
    pub channel_summary: String,
    pub scope_notice: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchActionResultDto {
    pub action: String, // "activated_existing" | "launched_new"
    pub launched_at: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootstrapBundleDto {
    pub platforms: Vec<PlatformDto>,
    pub desktop_clients: Vec<DesktopClientDto>,
    pub accounts: Vec<AccountDto>,
    pub runtimes: Vec<AccountRuntimeDto>,
    pub groups: Vec<GroupDto>,
    pub tags: Vec<TagDto>,
    pub proxies: Vec<ProxyConfigDto>,
    pub prompts: Vec<PromptDto>,
    pub prompt_categories: Vec<PromptCategoryDto>,
    pub launch_history: Vec<LaunchHistoryDto>,
    pub settings: std::collections::HashMap<String, String>,
    pub system: SystemOverviewDto,
}
