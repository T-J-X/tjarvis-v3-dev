//! Shared SQLx and libpq routing rules. The URL may contain a password.
use anyhow::{ensure, Context, Result};
use percent_encoding::percent_decode_str;
use sqlx::{postgres::PgConnectOptions, ConnectOptions};
use std::net::IpAddr;
use url::Url;

pub(super) struct Endpoint {
    pub url: Url,
    pub host: String,
    pub address: Option<IpAddr>,
}

pub(super) fn decode(value: &str) -> Result<String> {
    Ok(percent_decode_str(value)
        .decode_utf8()
        .context("invalid PostgreSQL URL encoding")?
        .into_owned())
}

impl Endpoint {
    pub fn parse(database_url: &str) -> Result<Self> {
        let inherited_address = std::env::var_os("PGHOSTADDR").is_some_and(|v| !v.is_empty());
        Self::parse_with_env(database_url, inherited_address)
    }

    fn parse_with_env(database_url: &str, inherited_address: bool) -> Result<Self> {
        let mut url = Url::parse(database_url).context("invalid DATABASE_URL")?;
        ensure!(
            matches!(url.scheme(), "postgres" | "postgresql") && url.fragment().is_none(),
            "DATABASE_URL must be a PostgreSQL URL"
        );
        let authority = url.host_str().unwrap_or_default();
        let mut host = decode(authority)?;
        // SQLx decodes socket authorities, but leaves percent escapes in DNS names.
        ensure!(
            host == authority || host.starts_with('/'),
            "use a literal PostgreSQL hostname or an encoded socket directory"
        );
        let mut host_override = false;
        let mut address = None;
        for (key, value) in url.query_pairs() {
            match key.as_ref() {
                "host" => {
                    ensure!(
                        !host_override && !value.is_empty(),
                        "expected a single PostgreSQL host"
                    );
                    // Setting a later hostname does not clear SQLx's socket option.
                    ensure!(
                        !host.starts_with('/') || value.starts_with('/'),
                        "cannot override a PostgreSQL socket with a TCP host"
                    );
                    host = value.into_owned();
                    host_override = true;
                }
                "hostaddr" => {
                    ensure!(address.is_none(), "expected one PostgreSQL hostaddr");
                    address = Some(
                        value
                            .parse::<IpAddr>()
                            .context("invalid PostgreSQL hostaddr")?,
                    );
                }
                _ => {}
            }
        }
        ensure!(
            !host.contains([',', '\0']),
            "expected one PostgreSQL host or socket"
        );
        let socket = host.starts_with('/');
        ensure!(
            !socket || address.is_none(),
            "a PostgreSQL socket cannot use hostaddr"
        );
        // SQLx 0.9.1 can inherit a TCP address even with an explicit hostname.
        // Backups clear the environment, so never let that redirect only the pool.
        ensure!(
            socket || address.is_some() || !inherited_address,
            "unset PGHOSTADDR or supply hostaddr explicitly in DATABASE_URL"
        );
        if let Some(ip) = address.filter(|_| host.is_empty()) {
            // Avoid SQLx choosing a local socket or a different TLS identity.
            host = ip.to_string();
            url.query_pairs_mut().append_pair("host", &host);
        }
        // libpq expects unbracketed IPv6 addresses, as used by SQLx for TLS.
        if let Some(ip) = host.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            ip.parse::<std::net::Ipv6Addr>()
                .context("invalid PostgreSQL IPv6 host")?;
            host = ip.to_owned();
        }
        Ok(Self { url, host, address })
    }

    pub fn options(&self) -> Result<PgConnectOptions> {
        PgConnectOptions::from_url(&self.url).context("invalid PostgreSQL connection options")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn implicit_tcp_redirect_is_rejected_but_explicit_address_and_socket_win() -> Result<()> {
        let base = "postgres://fixture:fixture@db.example.invalid/sample";
        let error = Endpoint::parse_with_env(base, true)
            .err()
            .context("accepted PGHOSTADDR")?;
        assert!(error.to_string().contains("PGHOSTADDR"));
        let tcp = Endpoint::parse_with_env(&format!("{base}?hostaddr=192.0.2.8"), true)?;
        assert_eq!(tcp.options()?.get_host(), "db.example.invalid");
        assert_eq!(tcp.address, Some("192.0.2.8".parse()?));
        for s in [
            "postgres://fixture:fixture@%2Ffixture/sample",
            "postgres://fixture:fixture@localhost/sample?host=%2Ffixture",
        ] {
            let socket = Endpoint::parse_with_env(s, true)?;
            assert_eq!(socket.host, "/fixture");
            assert_eq!(
                socket
                    .options()?
                    .get_socket()
                    .context("missing socket")?
                    .to_str(),
                Some("/fixture")
            );
            assert_eq!(socket.address, None);
        }
        Ok(())
    }

    #[test]
    fn ambiguous_or_malformed_targets_fail_before_connecting() {
        for target in [
            "localhost/sample?hostaddr=not-an-address",
            "localhost/sample?hostaddr=192.0.2.1,192.0.2.2",
            "localhost/sample?hostaddr=192.0.2.1&hostaddr=192.0.2.2",
            "localhost/sample?host=first&host=second",
            "localhost/sample?host=first,second",
            "localhost/sample?host=",
            "localhost/sample?host=%2Ffixture&hostaddr=192.0.2.1",
            "%2Ffixture/sample?hostaddr=192.0.2.1",
            "%2Ffixture/sample?host=localhost",
            "db%2Eexample.invalid/sample",
        ] {
            let input = format!("postgres://fixture:synthetic@{target}");
            let Err(error) = Endpoint::parse_with_env(&input, false) else {
                panic!("accepted {target}");
            };
            assert!(!format!("{error:#}").contains("synthetic"));
        }
    }
}
