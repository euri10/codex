/// The current Codex CLI version as embedded at compile time.
pub const CODEX_CLI_VERSION: &str = if cfg!(test) {
    // Keep UI geometry and local-build warning fixtures independent of release stamping.
    "0.0.0"
} else {
    env!("CARGO_PKG_VERSION")
};
