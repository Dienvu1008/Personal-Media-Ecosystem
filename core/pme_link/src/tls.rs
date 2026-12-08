//! Pinned mutual TLS 1.3 (proposal N5; node-trust 8.1 items 1, 2, 4, 6).
//!
//! * TLS 1.3 only. The rustls `tls12` feature is not compiled in.
//! * No certificate authority. The Device accepts the Hub only when the Hub certificate's
//!   fingerprint equals the pin that came with the pairing code. The Hub requires a client
//!   certificate and a valid handshake signature (proof that the peer holds the key); which keys
//!   it lets in is decided by the Hub's registry right after the handshake.
//! * No session resumption: every connection is a full handshake, so a revocation is never skipped
//!   by a resumed session.
//! * The crypto provider is chosen in `provider()` and nowhere else (ADR-026 note).

use pme_identity::{Fingerprint, Identity};
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::crypto::{CryptoProvider, WebPkiSupportedAlgorithms};
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime};
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::{
    CertificateError, ClientConfig, DigitallySignedStruct, DistinguishedName, Error, ServerConfig,
    SignatureScheme,
};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// The provisional provider (Reviewer decision Q2). Replacing it is a change here only.
pub fn provider() -> Arc<CryptoProvider> {
    Arc::new(rustls::crypto::aws_lc_rs::default_provider())
}

/// The name the Device asks for. It carries no trust; the pin decides.
pub const HUB_SERVER_NAME: &str = "pme-hub";

fn key_of(identity: &Identity) -> PrivateKeyDer<'static> {
    PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
        identity.private_key_pkcs8().to_vec(),
    ))
}

fn cert_of(identity: &Identity) -> Vec<CertificateDer<'static>> {
    vec![CertificateDer::from(identity.certificate_der().to_vec())]
}

fn verify13(
    algs: &WebPkiSupportedAlgorithms,
    message: &[u8],
    cert: &CertificateDer<'_>,
    dss: &DigitallySignedStruct,
) -> Result<HandshakeSignatureValid, Error> {
    rustls::crypto::verify_tls13_signature(message, cert, dss, algs)
}

/// The Device's check of the Hub certificate: exact fingerprint match.
#[derive(Debug)]
pub struct PinnedHub {
    expected: Fingerprint,
    algs: WebPkiSupportedAlgorithms,
    mismatch: AtomicBool,
}

impl PinnedHub {
    /// A verifier pinned to `hub`, for a client configuration built elsewhere (tests that need a
    /// client without a certificate).
    pub fn new(hub: Fingerprint) -> Arc<PinnedHub> {
        Arc::new(PinnedHub {
            expected: hub,
            algs: provider().signature_verification_algorithms,
            mismatch: AtomicBool::new(false),
        })
    }

    /// True after a handshake failed because the Hub presented another key.
    pub fn saw_mismatch(&self) -> bool {
        self.mismatch.load(Ordering::SeqCst)
    }
}

impl ServerCertVerifier for PinnedHub {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, Error> {
        match Fingerprint::of_certificate(end_entity) {
            Ok(fp) if fp == self.expected => Ok(ServerCertVerified::assertion()),
            Ok(_) => {
                self.mismatch.store(true, Ordering::SeqCst);
                Err(Error::InvalidCertificate(
                    CertificateError::ApplicationVerificationFailure,
                ))
            }
            Err(_) => Err(Error::InvalidCertificate(CertificateError::BadEncoding)),
        }
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        Err(Error::PeerIncompatible(
            rustls::PeerIncompatible::Tls12NotOffered,
        ))
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        verify13(&self.algs, message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algs.supported_schemes()
    }
}

/// The Hub's handshake check of a Device: a client certificate is mandatory and must be signed
/// for in the handshake. The registry decision follows the handshake.
#[derive(Debug)]
pub struct ClientKeyRequired {
    algs: WebPkiSupportedAlgorithms,
}

impl ClientCertVerifier for ClientKeyRequired {
    fn offer_client_auth(&self) -> bool {
        true
    }

    fn client_auth_mandatory(&self) -> bool {
        true
    }

    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        &[]
    }

    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _now: UnixTime,
    ) -> Result<ClientCertVerified, Error> {
        Fingerprint::of_certificate(end_entity)
            .map(|_| ClientCertVerified::assertion())
            .map_err(|_| Error::InvalidCertificate(CertificateError::BadEncoding))
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        Err(Error::PeerIncompatible(
            rustls::PeerIncompatible::Tls12NotOffered,
        ))
    }

    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, Error> {
        verify13(&self.algs, message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algs.supported_schemes()
    }
}

fn tls_error(e: Error) -> std::io::Error {
    std::io::Error::other(e)
}

/// Client configuration for a Device that pins `hub`. The returned verifier reports a mismatch.
pub fn client_config(
    identity: &Identity,
    hub: Fingerprint,
) -> std::io::Result<(Arc<ClientConfig>, Arc<PinnedHub>)> {
    let provider = provider();
    let verifier = Arc::new(PinnedHub {
        expected: hub,
        algs: provider.signature_verification_algorithms,
        mismatch: AtomicBool::new(false),
    });
    let mut config = ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(tls_error)?
        .dangerous()
        .with_custom_certificate_verifier(verifier.clone())
        .with_client_auth_cert(cert_of(identity), key_of(identity))
        .map_err(tls_error)?;
    config.resumption = rustls::client::Resumption::disabled();
    config.enable_early_data = false;
    Ok((Arc::new(config), verifier))
}

/// Server configuration for the Hub.
pub fn server_config(identity: &Identity) -> std::io::Result<Arc<ServerConfig>> {
    let provider = provider();
    let verifier = Arc::new(ClientKeyRequired {
        algs: provider.signature_verification_algorithms,
    });
    let mut config = ServerConfig::builder_with_provider(provider)
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(tls_error)?
        .with_client_cert_verifier(verifier)
        .with_single_cert(cert_of(identity), key_of(identity))
        .map_err(tls_error)?;
    config.session_storage = Arc::new(rustls::server::NoServerSessionStorage {});
    config.send_tls13_tickets = 0;
    config.max_early_data_size = 0;
    Ok(Arc::new(config))
}

/// The fingerprint of the certificate a peer presented, if any.
pub fn peer_fingerprint(certs: Option<&[CertificateDer<'_>]>) -> Option<(Fingerprint, Vec<u8>)> {
    let cert = certs?.first()?;
    let fp = Fingerprint::of_certificate(cert).ok()?;
    let spki = pme_identity::spki_of_certificate(cert.as_ref()).ok()?;
    Some((fp, spki))
}
