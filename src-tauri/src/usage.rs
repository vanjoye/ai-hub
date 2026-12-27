use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManualUsageRecord {
    pub quota_status: String, // "known" | "unknown" | "unsupported" | "manual_needed"
    pub quota_text: String,
    pub recorded_at: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageSnapshot {
    pub provider_id: String,
    pub status_code: String, // "known" | "unknown" | "unsupported" | "manual_needed"
    pub display_text: String,
    pub recorded_at: String,
}

/// Phase 2 unified UsageProvider interface.
/// Only official/authorized APIs may implement automatic quota queries in future versions;
/// unverified platforms strictly display manual records or honest fallback labels without fabricated numbers.
pub trait UsageProvider: Send + Sync {
    fn provider_id(&self) -> &'static str;
    fn resolve_usage(
        &self,
        platform_id: &str,
        latest_manual: Option<&ManualUsageRecord>,
    ) -> UsageSnapshot;
}

pub struct LocalHonestUsageProvider;

impl UsageProvider for LocalHonestUsageProvider {
    fn provider_id(&self) -> &'static str {
        "local_manual_v1"
    }

    fn resolve_usage(
        &self,
        _platform_id: &str,
        latest_manual: Option<&ManualUsageRecord>,
    ) -> UsageSnapshot {
        match latest_manual {
            Some(rec) => {
                let code = rec.quota_status.as_str();
                let display = match code {
                    "known" if !rec.quota_text.trim().is_empty() => rec.quota_text.trim().to_string(),
                    "unsupported" => "暂不支持".to_string(),
                    "manual_needed" => "需手动更新".to_string(),
                    _ => {
                        if !rec.quota_text.trim().is_empty() {
                            rec.quota_text.trim().to_string()
                        } else {
                            "未知".to_string()
                        }
                    }
                };
                UsageSnapshot {
                    provider_id: self.provider_id().to_string(),
                    status_code: code.to_string(),
                    display_text: display,
                    recorded_at: rec.recorded_at.clone(),
                }
            }
            None => UsageSnapshot {
                provider_id: self.provider_id().to_string(),
                status_code: "unknown".to_string(),
                display_text: "未知".to_string(),
                recorded_at: String::new(),
            },
        }
    }
}
