//! Static build info for Mem Labs 2026.

pub const BUILD_VERSION: &str  = "v1.5.28";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "a8ebee4d4c9d";
pub const BUILD_TIMESTAMP: u64 = 1718913514;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Mem Labs 2026", BUILD_VERSION, BUILD_CHANNEL)
}
