//! Static build info for Cartoon Animator 5 Pro.

pub const BUILD_VERSION: &str  = "v1.5.28";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "9c05d06c2641";
pub const BUILD_TIMESTAMP: u64 = 1717067905;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Cartoon Animator 5 Pro", BUILD_VERSION, BUILD_CHANNEL)
}
