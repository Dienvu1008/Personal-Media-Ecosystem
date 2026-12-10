//! Device and Hub identity for increment 02.1 (device-identity.md section 3.1, proposal N3, N4, D8).
//!
//! * The identity key KI is an Ed25519 key pair. Its private key is kept as PKCS#8, a standard
//!   format that no library owns, so a change of crypto provider (ADR-026) changes no stored data.
//! * The credential is a self-signed X.509 certificate made from KI each time the identity is
//!   loaded. Nobody trusts it because of its signature chain; peers trust it only when its
//!   fingerprint matches a pin (A-I01).
//! * The fingerprint is SHA-256 over the certificate's SubjectPublicKeyInfo. Code compares all 32
//!   bytes; people compare the first 16, shown as 8 groups of 4 hex digits.
//! * Storage: Windows protects the key file with DPAPI for the current user; other systems write a
//!   file of mode 0600 and refuse to load one that others can read (disclosed limitation).

mod store;

pub use store::{
    KeyProtection, load, load_or_create, load_secret, platform_protection, save_new, save_secret,
};

use sha2::{Digest, Sha256};
use std::fmt;

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    /// The key or certificate could not be generated or parsed.
    Key(String),
    /// A certificate that is not a valid X.509 certificate.
    BadCertificate,
    /// The key file exists but is not in the expected format.
    BadKeyFile,
    /// On Unix, the key file can be read by other users. It is not loaded.
    KeyFileTooOpen {
        mode: u32,
    },
    /// An identity already exists at this place and is never overwritten.
    AlreadyExists,
    /// The platform store refused to protect or unprotect the key.
    PlatformStore(String),
}

pub type Result<T> = std::result::Result<T, Error>;

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "identity I/O error: {e}"),
            Error::Key(e) => write!(f, "identity key error: {e}"),
            Error::BadCertificate => write!(f, "not a valid certificate"),
            Error::BadKeyFile => write!(f, "the identity key file is not in the expected format"),
            Error::KeyFileTooOpen { mode } => write!(
                f,
                "the identity key file has mode {mode:o}; it must not be readable by other users (0600)"
            ),
            Error::AlreadyExists => {
                write!(f, "an identity already exists and is never overwritten")
            }
            Error::PlatformStore(e) => write!(f, "platform key store error: {e}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Error {
        Error::Io(e)
    }
}

impl From<rcgen::Error> for Error {
    fn from(e: rcgen::Error) -> Error {
        Error::Key(e.to_string())
    }
}

/// SHA-256 of a SubjectPublicKeyInfo. Equality compares all 32 bytes.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Fingerprint([u8; 32]);

impl Fingerprint {
    pub fn of_spki(spki_der: &[u8]) -> Fingerprint {
        Fingerprint(Sha256::digest(spki_der).into())
    }

    /// Fingerprint of the public key inside a DER certificate. Parsing uses the same library that
    /// rustls uses to read certificates.
    pub fn of_certificate(cert_der: &[u8]) -> Result<Fingerprint> {
        Ok(Fingerprint::of_spki(&spki_of_certificate(cert_der)?))
    }

    pub fn from_bytes(bytes: [u8; 32]) -> Fingerprint {
        Fingerprint(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// 64 lowercase hex digits, the form stored in the registry.
    pub fn to_hex(&self) -> String {
        self.0.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Parses 64 hex digits (either case). Anything else is `None`.
    pub fn parse_hex(s: &str) -> Option<Fingerprint> {
        let s = s.as_bytes();
        if s.len() != 64 {
            return None;
        }
        let mut out = [0u8; 32];
        for (i, pair) in s.chunks(2).enumerate() {
            let hi = (pair[0] as char).to_digit(16)?;
            let lo = (pair[1] as char).to_digit(16)?;
            out[i] = (hi * 16 + lo) as u8;
        }
        Some(Fingerprint(out))
    }

    /// The form people compare: the first 16 bytes as 8 groups of 4 hex digits.
    pub fn grouped(&self) -> String {
        let hex = self.to_hex();
        hex.as_bytes()[..32]
            .chunks(4)
            .map(|c| std::str::from_utf8(c).unwrap_or(""))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

impl fmt::Debug for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Fingerprint({})", self.to_hex())
    }
}

impl fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.grouped())
    }
}

/// The SubjectPublicKeyInfo (DER, with its SEQUENCE header) of a DER certificate.
pub fn spki_of_certificate(cert_der: &[u8]) -> Result<Vec<u8>> {
    let der = rustls_pki_types::CertificateDer::from(cert_der);
    let cert = webpki::EndEntityCert::try_from(&der).map_err(|_| Error::BadCertificate)?;
    Ok(cert.subject_public_key_info().as_ref().to_vec())
}

/// An identity key KI with its certificate. The private key stays in this value and in its key
/// file; it is never sent anywhere.
pub struct Identity {
    pkcs8: Vec<u8>,
    cert_der: Vec<u8>,
    fingerprint: Fingerprint,
}

impl fmt::Debug for Identity {
    // Never prints key bytes.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Identity")
            .field("fingerprint", &self.fingerprint)
            .finish_non_exhaustive()
    }
}

/// Common name written into every certificate. The name carries no trust (principle 1).
const COMMON_NAME: &str = "pme-node";

impl Identity {
    /// Generates a new Ed25519 key pair from the operating system's random source.
    pub fn generate() -> Result<Identity> {
        let key = rcgen::KeyPair::generate_for(&rcgen::PKCS_ED25519)?;
        Identity::from_key(key)
    }

    /// Rebuilds the identity from a stored PKCS#8 key. The certificate is made again; the
    /// fingerprint depends only on the public key, so it does not change.
    pub fn from_pkcs8(pkcs8: &[u8]) -> Result<Identity> {
        let key = rcgen::KeyPair::try_from(pkcs8)?;
        if key.algorithm() != &rcgen::PKCS_ED25519 {
            return Err(Error::Key("the stored key is not Ed25519".into()));
        }
        Identity::from_key(key)
    }

    fn from_key(key: rcgen::KeyPair) -> Result<Identity> {
        let mut params = rcgen::CertificateParams::new(Vec::<String>::new())?;
        let mut dn = rcgen::DistinguishedName::new();
        dn.push(rcgen::DnType::CommonName, COMMON_NAME);
        params.distinguished_name = dn;
        // The certificate's own dates are not used for trust (the registry holds the credential
        // validity, A-I03); a wide window keeps clock skew from breaking a handshake.
        params.not_before = rcgen::date_time_ymd(2020, 1, 1);
        params.not_after = rcgen::date_time_ymd(9999, 12, 31);
        let cert = params.self_signed(&key)?;
        let cert_der = cert.der().to_vec();
        let fingerprint = Fingerprint::of_certificate(&cert_der)?;
        Ok(Identity {
            pkcs8: key.serialize_der(),
            cert_der,
            fingerprint,
        })
    }

    pub fn fingerprint(&self) -> Fingerprint {
        self.fingerprint
    }

    /// The self-signed certificate presented in the TLS handshake.
    pub fn certificate_der(&self) -> &[u8] {
        &self.cert_der
    }

    /// An Ed25519 signature over `msg` with KI (used by the Hub for Protection_Receipts).
    pub fn sign(&self, msg: &[u8]) -> Result<Vec<u8>> {
        use rcgen::SigningKey;
        let key = rcgen::KeyPair::try_from(self.pkcs8.as_slice())?;
        Ok(key.sign(msg)?)
    }

    /// The 32-byte Ed25519 public key (the last 32 bytes of the SubjectPublicKeyInfo).
    pub fn public_key(&self) -> Result<[u8; 32]> {
        let spki = spki_of_certificate(&self.cert_der)?;
        spki.get(spki.len().saturating_sub(32)..)
            .and_then(|s| s.try_into().ok())
            .ok_or(Error::BadCertificate)
    }

    /// The PKCS#8 private key, for the TLS configuration and for storage only.
    pub fn private_key_pkcs8(&self) -> &[u8] {
        &self.pkcs8
    }
}
