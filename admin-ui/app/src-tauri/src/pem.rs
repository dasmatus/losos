//! A certificate as PEM text, the form `WebKitGTK` and macOS's `security`
//! read.

pub(crate) struct Pem;

impl Pem {
    /// DER in base64 lines of 64, between the certificate markers.
    pub(crate) fn certificate(der: &[u8]) -> String {
        use base64::Engine as _;
        let encoded = base64::engine::general_purpose::STANDARD.encode(der);
        let body = encoded
            .as_bytes()
            .chunks(64)
            .map(String::from_utf8_lossy)
            .collect::<Vec<_>>()
            .join("\n");
        format!("-----BEGIN CERTIFICATE-----\n{body}\n-----END CERTIFICATE-----\n")
    }
}
