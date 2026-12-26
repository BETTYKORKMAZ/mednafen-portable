//! Static build info for Mednafen Portable.

pub const BUILD_VERSION: &str  = "v3.4.26";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "e22cec33d0b6";
pub const BUILD_TIMESTAMP: u64 = 1722010216;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Mednafen Portable", BUILD_VERSION, BUILD_CHANNEL)
}
