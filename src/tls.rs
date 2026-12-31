//! TLS client dengan penerimaan sertifikat apa adanya, sama seperti perilaku
//! lama app (TV LG memakai sertifikat self-signed di LAN rumah).

use std::io::{Read, Write};
use std::net::TcpStream;

/// Stream TLS yang bisa dipakai generik (tanpa trait object ganda).
pub enum AnyStream {
    #[cfg(not(target_os = "android"))]
    Native(native_tls::TlsStream<TcpStream>),
    #[cfg(target_os = "android")]
    Rustls(rustls::StreamOwned<rustls::ClientConnection, TcpStream>),
}

pub fn connect_boxed(host: &str, tcp: TcpStream) -> Result<AnyStream, String> {
    Ok(match connect_tls(host, tcp)? {
        #[cfg(not(target_os = "android"))]
        s => AnyStream::Native(s),
        #[cfg(target_os = "android")]
        s => AnyStream::Rustls(s),
    })
}

impl Read for AnyStream {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        match self {
            #[cfg(not(target_os = "android"))]
            AnyStream::Native(s) => s.read(buf),
            #[cfg(target_os = "android")]
            AnyStream::Rustls(s) => s.read(buf),
        }
    }
}

impl Write for AnyStream {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self {
            #[cfg(not(target_os = "android"))]
            AnyStream::Native(s) => s.write(buf),
            #[cfg(target_os = "android")]
            AnyStream::Rustls(s) => s.write(buf),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self {
            #[cfg(not(target_os = "android"))]
            AnyStream::Native(s) => s.flush(),
            #[cfg(target_os = "android")]
            AnyStream::Rustls(s) => s.flush(),
        }
    }
}

#[cfg(not(target_os = "android"))]
pub type TlsSock = native_tls::TlsStream<TcpStream>;

#[cfg(target_os = "android")]
pub type TlsSock = rustls::StreamOwned<rustls::ClientConnection, TcpStream>;

#[cfg(not(target_os = "android"))]
pub fn connect_tls(host: &str, tcp: TcpStream) -> Result<TlsSock, String> {
    native_tls::TlsConnector::builder()
        .danger_accept_invalid_certs(true)
        .danger_accept_invalid_hostnames(true)
        .build()
        .map_err(|e| e.to_string())?
        .connect(host, tcp)
        .map_err(|e| e.to_string())
}

#[cfg(target_os = "android")]
pub fn connect_tls(host: &str, tcp: TcpStream) -> Result<TlsSock, String> {
    use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
    use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
    use rustls::{
        ClientConfig, ClientConnection, DigitallySignedStruct, Error, SignatureScheme,
    };
    use std::sync::Arc;

    #[derive(Debug)]
    struct NoVerify;

    impl ServerCertVerifier for NoVerify {
        fn verify_server_cert(
            &self,
            _end_entity: &CertificateDer<'_>,
            _intermediates: &[CertificateDer<'_>],
            _server_name: &ServerName<'_>,
            _ocsp: &[u8],
            _now: UnixTime,
        ) -> Result<ServerCertVerified, Error> {
            Ok(ServerCertVerified::assertion())
        }

        fn verify_tls12_signature(
            &self,
            _message: &[u8],
            _cert: &CertificateDer<'_>,
            _dss: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, Error> {
            Ok(HandshakeSignatureValid::assertion())
        }

        fn verify_tls13_signature(
            &self,
            _message: &[u8],
            _cert: &CertificateDer<'_>,
            _dss: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, Error> {
            Ok(HandshakeSignatureValid::assertion())
        }

        fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
            rustls::crypto::ring::default_provider()
                .signature_verification_algorithms
                .supported_schemes()
                .to_vec()
        }
    }

    let server_name: ServerName<'static> = match host.parse::<std::net::IpAddr>() {
        Ok(ip) => ServerName::IpAddress(ip.into()),
        Err(_) => ServerName::try_from(host.to_owned())
            .map_err(|e| format!("nama server tidak valid: {e}"))?,
    };
    let config = ClientConfig::builder()
        .dangerous()
        .with_custom_certificate_verifier(Arc::new(NoVerify))
        .with_no_client_auth();
    let conn = ClientConnection::new(Arc::new(config), server_name)
        .map_err(|e| e.to_string())?;
    Ok(rustls::StreamOwned::new(conn, tcp))
}
