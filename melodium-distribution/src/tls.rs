//! TLS settings of the distribution protocol, shared by the listening engine and the
//! engine that asked for the distribution.
//!
//! Both ends use TLS 1.3 only, with the aws-lc-rs crypto provider. Its default key
//! exchange groups start with the hybrid post-quantum `X25519MLKEM768` (ML-KEM-768 with
//! X25519), so two up-to-date engines negotiate it, while a peer that does not offer it
//! falls back to a classical group such as `X25519`.
//!
//! The provider is given explicitly instead of relying on a process-wide default, so the
//! settings stay the same whatever other providers are compiled in the binary or plugin.

use futures_rustls::rustls::{
    crypto::{aws_lc_rs, CryptoProvider},
    version::TLS13,
    ClientConfig, RootCertStore, ServerConfig,
};
use std::sync::Arc;

/// Crypto provider used by both ends of the distribution protocol.
pub fn crypto_provider() -> Arc<CryptoProvider> {
    Arc::new(aws_lc_rs::default_provider())
}

/// TLS settings of a listening engine, presenting the given certificate chain and its
/// PKCS#8 private key, both in PEM format.
pub fn server_config(
    mut certificate_chain: &[u8],
    mut key: &[u8],
) -> Result<ServerConfig, Box<dyn std::error::Error>> {
    let certs = rustls_pemfile::certs(&mut certificate_chain)
        .filter_map(|res| res.ok())
        .collect();
    let key = rustls_pemfile::pkcs8_private_keys(&mut key)
        .next()
        .ok_or("no PKCS#8 private key found")??;

    Ok(ServerConfig::builder_with_provider(crypto_provider())
        .with_protocol_versions(&[&TLS13])?
        .with_no_client_auth()
        .with_single_cert(certs, futures_rustls::pki_types::PrivateKeyDer::Pkcs8(key))?)
}

/// TLS settings of an engine connecting to a listening one, trusting every root
/// certificate of the given PEM bundle.
pub fn client_config(
    mut root_certificates: &[u8],
) -> Result<ClientConfig, Box<dyn std::error::Error>> {
    let mut root_store = RootCertStore::empty();
    root_store.add_parsable_certificates(
        rustls_pemfile::certs(&mut root_certificates).filter_map(|cert| cert.ok()),
    );

    Ok(ClientConfig::builder_with_provider(crypto_provider())
        .with_protocol_versions(&[&TLS13])?
        .with_root_certificates(root_store)
        .with_no_client_auth())
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_rustls::pki_types::ServerName;
    use futures_rustls::rustls::{
        crypto::ring, ClientConnection, Connection, NamedGroup, ServerConnection,
    };

    const CERTIFICATE_CHAIN: &[u8] = include_bytes!("../melodium-chain.pem");
    const LOCALHOST_KEY: &[u8] = include_bytes!("../melodium-localhost.key.pem");

    /// Peer settings built on the classical `ring` provider, which offers no post-quantum
    /// key exchange, as engines released before the switch to aws-lc-rs. rustls deprecates
    /// this provider for that very reason, hence the allowed deprecation.
    #[allow(deprecated)]
    fn classical_server_config() -> ServerConfig {
        let mut chain = CERTIFICATE_CHAIN;
        let mut key = LOCALHOST_KEY;
        let certs = rustls_pemfile::certs(&mut chain)
            .map(|cert| cert.unwrap())
            .collect();
        let key = rustls_pemfile::pkcs8_private_keys(&mut key)
            .next()
            .unwrap()
            .unwrap();
        ServerConfig::builder_with_provider(Arc::new(ring::default_provider()))
            .with_protocol_versions(&[&TLS13])
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(certs, futures_rustls::pki_types::PrivateKeyDer::Pkcs8(key))
            .unwrap()
    }

    #[allow(deprecated)]
    fn classical_client_config() -> ClientConfig {
        let mut roots = melodium_certs::ROOT_CERTIFICATE;
        let mut root_store = RootCertStore::empty();
        root_store
            .add_parsable_certificates(rustls_pemfile::certs(&mut roots).map(|cert| cert.unwrap()));
        ClientConfig::builder_with_provider(Arc::new(ring::default_provider()))
            .with_protocol_versions(&[&TLS13])
            .unwrap()
            .with_root_certificates(root_store)
            .with_no_client_auth()
    }

    /// Runs a TLS handshake in memory, the client reaching `127.0.0.1` as `tls_stream` of
    /// `distrib-mel` does, and gives the key exchange group both ends agreed on.
    fn handshake(client: ClientConfig, server: ServerConfig) -> NamedGroup {
        let mut client = Connection::from(
            ClientConnection::new(
                Arc::new(client),
                ServerName::IpAddress(std::net::Ipv4Addr::LOCALHOST.into()),
            )
            .unwrap(),
        );
        let mut server = Connection::from(ServerConnection::new(Arc::new(server)).unwrap());

        fn transfer(from: &mut Connection, to: &mut Connection) {
            let mut buffer = Vec::new();
            while from.wants_write() {
                from.write_tls(&mut buffer).unwrap();
            }
            let mut buffer = buffer.as_slice();
            while !buffer.is_empty() {
                to.read_tls(&mut buffer).unwrap();
                to.process_new_packets().unwrap();
            }
        }

        while client.is_handshaking() || server.is_handshaking() {
            transfer(&mut client, &mut server);
            transfer(&mut server, &mut client);
        }

        let client_group = client.negotiated_key_exchange_group().unwrap().name();
        let server_group = server.negotiated_key_exchange_group().unwrap().name();
        assert_eq!(client_group, server_group);
        client_group
    }

    #[test]
    fn up_to_date_engines_negotiate_post_quantum_key_exchange() {
        let group = handshake(
            client_config(melodium_certs::ROOT_CERTIFICATE).unwrap(),
            server_config(CERTIFICATE_CHAIN, LOCALHOST_KEY).unwrap(),
        );
        assert_eq!(group, NamedGroup::X25519MLKEM768);
    }

    /// Asserts the group is a classical one the `ring` provider offers.
    fn assert_classical(group: NamedGroup) {
        assert!(ring::ALL_KX_GROUPS
            .iter()
            .any(|classical| classical.name() == group));
    }

    #[test]
    fn up_to_date_client_falls_back_with_classical_server() {
        let group = handshake(
            client_config(melodium_certs::ROOT_CERTIFICATE).unwrap(),
            classical_server_config(),
        );
        assert_classical(group);
    }

    #[test]
    fn classical_client_falls_back_with_up_to_date_server() {
        let group = handshake(
            classical_client_config(),
            server_config(CERTIFICATE_CHAIN, LOCALHOST_KEY).unwrap(),
        );
        assert_classical(group);
    }

    #[test]
    fn server_config_refuses_missing_key() {
        assert!(server_config(CERTIFICATE_CHAIN, b"").is_err());
    }
}
