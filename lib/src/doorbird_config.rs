use std::path::PathBuf;

/// DoorBird address, credentials and explicit HTTPS trust configuration.
#[derive(Default, serde::Deserialize)]
pub struct DoorbirdConfig {
    /// Device host name or IP address, without a scheme or path.
    pub ip: Option<String>,
    /// Device account name.
    pub username: Option<String>,
    /// Device account password.
    pub password: Option<String>,
    /// Path to a PEM-encoded device certificate trusted for HTTPS.
    pub device_certificate: Option<PathBuf>,
}

impl std::fmt::Debug for DoorbirdConfig {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DoorbirdConfig")
            .field("ip", &self.ip.as_ref().map(|_| "[redacted]"))
            .field("username", &self.username.as_ref().map(|_| "[redacted]"))
            .field("password", &self.password.as_ref().map(|_| "[redacted]"))
            .field(
                "device_certificate_configured",
                &self.device_certificate.is_some(),
            )
            .finish()
    }
}
