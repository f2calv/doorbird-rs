use std::{fs, net::IpAddr};

use reqwest::{redirect::Policy, Certificate, Client, Error, Response, Url};
use thiserror::Error as ThisError;

use crate::{doorbird_config::DoorbirdConfig, doorbird_models::*};

/// Errors raised while preparing a DoorBird client.
#[derive(Debug, ThisError)]
pub enum DoorbirdError {
    /// A required connection setting was absent.
    #[error("DoorBird configuration is missing required setting `{0}`")]
    MissingConfiguration(&'static str),
    /// The configured address was not a host name or IP address on HTTPS port 443.
    #[error("The DoorBird address must be a host name or IP address using HTTPS port 443")]
    InvalidDeviceAddress,
    /// The configured PEM certificate could not be read.
    #[error("The configured DoorBird certificate could not be read")]
    CertificateRead(#[source] std::io::Error),
    /// The configured PEM certificate could not be parsed.
    #[error("The configured DoorBird certificate is invalid")]
    InvalidCertificate(#[source] Error),
    /// The HTTPS client could not be configured.
    #[error("The DoorBird HTTPS client could not be configured")]
    HttpsClient(#[source] Error),
}

/// Authenticated DoorBird LAN API client requiring explicit certificate trust.
pub struct Doorbird {
    base_url: Url,
    client: Client,
    username: String,
    password: String,
}

impl std::fmt::Debug for Doorbird {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Doorbird")
            .field("device_url_configured", &true)
            .field("https_client_configured", &true)
            .field("username", &"[redacted]")
            .field("password", &"[redacted]")
            .finish()
    }
}

impl Doorbird {
    /// Creates a client using HTTPS and the configured PEM certificate as its only trust root.
    ///
    /// # Errors
    ///
    /// Returns an error when required settings are absent, the address is invalid, the certificate
    /// cannot be read or parsed, or the HTTPS client cannot be constructed.
    pub fn try_new(config: DoorbirdConfig) -> Result<Self, DoorbirdError> {
        let ip = config
            .ip
            .filter(|value| !value.trim().is_empty())
            .ok_or(DoorbirdError::MissingConfiguration("ip"))?;
        let username = config
            .username
            .filter(|value| !value.trim().is_empty())
            .ok_or(DoorbirdError::MissingConfiguration("username"))?;
        let password = config
            .password
            .filter(|value| !value.is_empty())
            .ok_or(DoorbirdError::MissingConfiguration("password"))?;
        let certificate_path = config
            .device_certificate
            .filter(|value| !value.as_os_str().is_empty())
            .ok_or(DoorbirdError::MissingConfiguration("device_certificate"))?;
        let base_url = build_device_url(&ip)?;
        let certificate_pem = fs::read(certificate_path).map_err(DoorbirdError::CertificateRead)?;
        let certificate =
            Certificate::from_pem(&certificate_pem).map_err(DoorbirdError::InvalidCertificate)?;
        let client = Client::builder()
            .tls_certs_only([certificate])
            .redirect(Policy::none())
            .build()
            .map_err(DoorbirdError::HttpsClient)?;

        Ok(Self {
            base_url,
            client,
            username,
            password,
        })
    }

    /// Requests a new authenticated API session.
    ///
    /// # Errors
    ///
    /// Returns an error when the HTTPS request fails, the response is unsuccessful or its body is
    /// not a valid session response.
    pub async fn get_session(&self) -> Result<SessionResponse, Error> {
        self.get(self.endpoint("getsession.cgi"))
            .await?
            .json()
            .await
            .map_err(Error::without_url)
    }

    /// Invalidates an existing session and requests a replacement.
    ///
    /// # Errors
    ///
    /// Returns an error when the HTTPS request fails, the response is unsuccessful or its body is
    /// not a valid session response.
    pub async fn invalidate_session(&self, old_session_id: &str) -> Result<SessionResponse, Error> {
        let mut url = self.endpoint("getsession.cgi");
        url.query_pairs_mut()
            .append_pair("invalidate", old_session_id);

        self.get(url)
            .await?
            .json()
            .await
            .map_err(Error::without_url)
    }

    /// Retrieves the current live image.
    ///
    /// # Errors
    ///
    /// Returns an error when the HTTPS request fails or the response is unsuccessful.
    pub async fn get_live_image(&self) -> Result<bytes::Bytes, Error> {
        self.get(self.endpoint("image.cgi"))
            .await?
            .bytes()
            .await
            .map_err(Error::without_url)
    }

    /// Retrieves device information.
    ///
    /// # Errors
    ///
    /// Returns an error when the HTTPS request fails, the response is unsuccessful or its body is
    /// not a valid information response.
    pub async fn get_info(&self) -> Result<InfoResponse, Error> {
        self.get(self.endpoint("info.cgi"))
            .await?
            .json()
            .await
            .map_err(Error::without_url)
    }

    /// Retrieves the configured favourites.
    ///
    /// # Errors
    ///
    /// Returns an error when the HTTPS request fails or the response is unsuccessful.
    pub async fn get_favorites(&self) -> Result<String, Error> {
        self.get(self.endpoint("favorites.cgi"))
            .await?
            .text()
            .await
            .map_err(Error::without_url)
    }

    /// Adds or updates a favourite.
    ///
    /// # Errors
    ///
    /// Returns an error when the HTTPS request fails or the response is unsuccessful.
    pub async fn add_favorite(
        &self,
        favorite_type: &str,
        title: &str,
        value: &str,
        id: Option<&str>,
    ) -> Result<String, Error> {
        Ok(self
            .get(favorite_url(
                &self.base_url,
                favorite_type,
                title,
                value,
                id,
            ))
            .await?
            .status()
            .to_string())
    }

    /// Opens the configured door relay.
    ///
    /// # Errors
    ///
    /// Returns an error when the HTTPS request fails or the response is unsuccessful.
    pub async fn open_door(&self) -> Result<String, Error> {
        self.get(self.endpoint("open-door.cgi"))
            .await?
            .text()
            .await
            .map_err(Error::without_url)
    }

    async fn get(&self, url: Url) -> Result<Response, Error> {
        self.client
            .get(url)
            .basic_auth(&self.username, Some(&self.password))
            .send()
            .await
            .map_err(Error::without_url)?
            .error_for_status()
            .map_err(Error::without_url)
    }

    fn endpoint(&self, path: &str) -> Url {
        let mut url = self.base_url.clone();
        url.set_path(&format!("/bha-api/{path}"));
        url
    }
}

fn build_device_url(ip: &str) -> Result<Url, DoorbirdError> {
    if ip.trim() != ip || ip.is_empty() {
        return Err(DoorbirdError::InvalidDeviceAddress);
    }

    let authority = match ip.parse::<IpAddr>() {
        Ok(IpAddr::V6(_)) => format!("[{ip}]"),
        _ => ip.to_owned(),
    };
    let url = Url::parse(&format!("https://{authority}"))
        .map_err(|_| DoorbirdError::InvalidDeviceAddress)?;

    if url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
        || url.port().is_some_and(|port| port != 443)
    {
        return Err(DoorbirdError::InvalidDeviceAddress);
    }

    Ok(url)
}

fn favorite_url(
    base_url: &Url,
    favorite_type: &str,
    title: &str,
    value: &str,
    id: Option<&str>,
) -> Url {
    let mut url = base_url.clone();
    url.set_path("/bha-api/favorites.cgi");
    let mut query = url.query_pairs_mut();
    query
        .append_pair("action", "save")
        .append_pair("type", favorite_type)
        .append_pair("title", title)
        .append_pair("value", value);
    if let Some(id) = id {
        query.append_pair("id", id);
    }

    drop(query);
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_device_url_uses_https_port_443() {
        let url = build_device_url("doorbird.example").expect("valid host");

        assert_eq!(url.scheme(), "https", "scheme = {}", url.scheme());
        assert_eq!(
            url.port_or_known_default(),
            Some(443),
            "port = {:?}",
            url.port_or_known_default()
        );
    }

    #[test]
    fn build_device_url_accepts_bare_ipv6_addresses() {
        let url = build_device_url("2001:db8::1").expect("valid IPv6 address");

        assert_eq!(
            url.as_str(),
            "https://[2001:db8::1]/",
            "serialized URL = {}",
            url
        );
    }

    #[test]
    fn build_device_url_rejects_nonstandard_port() {
        let result = build_device_url("doorbird.example:8443");

        assert!(
            matches!(&result, Err(DoorbirdError::InvalidDeviceAddress)),
            "result = {result:?}"
        );
    }

    #[test]
    fn build_device_url_rejects_paths_and_queries() {
        let result = build_device_url("doorbird.example/api?redirect=http://example.com");

        assert!(
            matches!(&result, Err(DoorbirdError::InvalidDeviceAddress)),
            "result = {result:?}"
        );
    }

    #[test]
    fn try_new_rejects_missing_device_address() {
        let result = Doorbird::try_new(DoorbirdConfig {
            ip: None,
            username: Some("user".to_owned()),
            password: Some("password".to_owned()),
            device_certificate: Some(std::path::PathBuf::from("unused.pem")),
        });

        assert!(
            matches!(&result, Err(DoorbirdError::MissingConfiguration("ip"))),
            "result = {result:?}"
        );
    }

    #[test]
    fn favorite_url_encodes_query_values() {
        let base_url = build_device_url("doorbird.example").expect("valid host");
        let url = favorite_url(
            &base_url,
            "http",
            "A & B",
            "https://example.com/a?x=1&y=2",
            Some("1"),
        );
        let query = url
            .query_pairs()
            .map(|(key, value)| (key.into_owned(), value.into_owned()))
            .collect::<Vec<_>>();

        assert_eq!(
            query,
            vec![
                ("action".to_owned(), "save".to_owned()),
                ("type".to_owned(), "http".to_owned()),
                ("title".to_owned(), "A & B".to_owned()),
                (
                    "value".to_owned(),
                    "https://example.com/a?x=1&y=2".to_owned()
                ),
                ("id".to_owned(), "1".to_owned()),
            ],
            "query pairs = {query:?}"
        );
    }
}
