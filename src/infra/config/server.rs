//! HTTP server settings.
//!
//! The reference has no equivalent: its listen address is passed to uvicorn,
//! whose default is `127.0.0.1:8000`. This port uses the same default.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use super::ConfigError;
use super::sources::Values;

const BIND_ADDRESS: &str = "restling_bind_address";

const DEFAULT_BIND_ADDRESS: SocketAddr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 8000);

/// Validated HTTP server settings.
#[derive(Debug, Clone)]
pub struct ServerSettings {
    bind_address: SocketAddr,
}

impl ServerSettings {
    /// Reads and validates the server settings.
    ///
    /// `RESTLING_BIND_ADDRESS` must be an IP address and a non-zero port,
    /// such as `127.0.0.1:8001` or `[::1]:8001`. Host names are not resolved.
    pub(super) fn from_values(values: &Values) -> Result<Self, ConfigError> {
        let bind_address = match values.optional(BIND_ADDRESS) {
            None => DEFAULT_BIND_ADDRESS,
            Some(raw) => {
                let address: SocketAddr = raw.parse().map_err(|_| ConfigError)?;
                if address.port() == 0 {
                    return Err(ConfigError);
                }
                address
            }
        };
        Ok(Self { bind_address })
    }

    /// Address and port the HTTP server listens on.
    pub fn bind_address(&self) -> SocketAddr {
        self.bind_address
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bind_address(entries: &[(&str, &str)]) -> Result<SocketAddr, ConfigError> {
        let environment = entries
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()));
        let values = Values::merge(environment, Vec::new());
        ServerSettings::from_values(&values).map(|settings| settings.bind_address())
    }

    #[test]
    fn defaults_to_uvicorn_address() {
        assert_eq!(bind_address(&[]).unwrap().to_string(), "127.0.0.1:8000");
    }

    #[test]
    fn accepts_ipv4_and_ipv6_addresses() {
        let ipv4 = bind_address(&[("RESTLING_BIND_ADDRESS", "127.0.0.1:8001")]).unwrap();
        let ipv6 = bind_address(&[("restling_bind_address", "[::1]:8001")]).unwrap();

        assert_eq!(ipv4.to_string(), "127.0.0.1:8001");
        assert_eq!(ipv6.to_string(), "[::1]:8001");
    }

    #[test]
    fn rejects_invalid_addresses() {
        for value in [
            "",
            "8001",
            "127.0.0.1",
            "localhost:8001",
            "127.0.0.1:0",
            "127.0.0.1:65536",
            "::1:8001",
        ] {
            assert!(
                bind_address(&[("RESTLING_BIND_ADDRESS", value)]).is_err(),
                "{value:?} must be rejected"
            );
        }
    }
}
