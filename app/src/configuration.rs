use config::{Config, ConfigError, File};
use lib::doorbird_config::DoorbirdConfig;

/// Loads the DoorBird settings from files and environment overrides.
///
/// # Errors
///
/// Returns an error when the configuration sources cannot be loaded or parsed.
pub(super) fn get_doorbird_config() -> Result<DoorbirdConfig, ConfigError> {
    Config::builder()
        .add_source(File::with_name("appsettings.toml"))
        .add_source(File::with_name("appsettings.local.toml").required(false))
        .add_source(
            config::Environment::with_prefix("APP")
                .prefix_separator("_")
                .separator("__"),
        )
        .build()?
        .get("doorbird_config")
}
