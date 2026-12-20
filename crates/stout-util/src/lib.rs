//! Small shared helpers used across the stout crates.

pub mod extract;
mod hash;
mod http;
pub mod path;
mod platform;
mod tool;
pub mod url;

pub use extract::{
    extract_tar, ExtractError, ExtractHook, ExtractLimits, ExtractOptions, NoopHook,
};
pub use hash::{json_hash_matches, sha256_bytes, sha256_file};
pub use http::{
    client_builder, read_all_capped, read_capped, Error, CA_BUNDLE_ENV, MAX_DOWNLOAD_SIZE,
};
pub use platform::{
    current_macos_version, detect_platform, macos_codename_for_major, macos_version_for_codename,
    parse_macos_version, Arch,
};
pub use tool::{is_untrusted_prefix_dir, tool_command, trusted_tool_path};
pub use url::redact_url;

/// Install the process-wide rustls crypto provider exactly once.
///
/// The workspace's reqwest uses its `rustls` feature, which links rustls with
/// its default aws-lc-rs provider (which needs a C toolchain/CMake to build);
/// stout-util additionally enables the `ring` feature, so both providers are
/// linked at runtime. On first TLS use rustls would otherwise install a
/// provider lazily from enabled crate features, preferring aws-lc-rs. Pinning
/// ring up front makes the choice deterministic; the `Err` is ignored because
/// another component may already have installed a provider, in which case
/// that one stays. Call this before creating a reqwest client; it is
/// idempotent.
pub fn install_crypto_provider() {
    use std::sync::Once;
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
}
