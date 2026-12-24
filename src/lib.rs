//! Core of Intune Restore Point Manager.
//!
//! Everything that decides something (policy validation, schedule, name, retention, the engine flow) is plain Rust
//! with no Windows dependency, so it is unit tested on any platform. Everything that touches Windows lives in [`win`]
//! behind the [`engine::Host`] trait.

pub mod backoff;
pub mod cli;
pub mod clock;
pub mod dotnet;
pub mod engine;
pub mod json;
pub mod name;
pub mod policy;
pub mod retention;
pub mod schedule;
pub mod state;

#[cfg(windows)]
pub mod win;

/// Product version, the single source for the executable, the installer and the reports.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// 64-bit FNV-1a with a final mix. The same text gives the same number in every version and on every device: the state
/// key and the per-device delay depend on that.
pub(crate) fn hash(text: &str) -> u64 {
    let mut h = text.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    h = (h ^ (h >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    h ^ (h >> 31)
}

#[cfg(test)]
mod tests {
    #[test]
    fn hash_never_changes() {
        assert_eq!(super::hash(""), 0xf52a_15e9_a9b5_e89b);
    }
}
