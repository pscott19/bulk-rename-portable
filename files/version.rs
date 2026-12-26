//! Static build info for Bulk Rename Portable.

pub const BUILD_VERSION: &str  = "v3.8.5";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "46085f8b9dcd";
pub const BUILD_TIMESTAMP: u64 = 1763076228;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Bulk Rename Portable", BUILD_VERSION, BUILD_CHANNEL)
}
