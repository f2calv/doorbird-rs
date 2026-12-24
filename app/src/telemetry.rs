use tracing_subscriber::{filter::LevelFilter, EnvFilter};

/// Installs the application logging subscriber.
///
/// # Errors
///
/// Returns an error when `RUST_LOG` is invalid or a global subscriber is already installed.
pub(super) fn init() -> Result<(), Box<dyn std::error::Error>> {
    let filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .from_env()?;
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .try_init()
        .map_err(std::io::Error::other)?;
    Ok(())
}
