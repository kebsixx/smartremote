use std::io::{Read, Write};
use std::net::TcpStream;

const HOST: &str = "api.github.com";
const PATH: &str = "/repos/kebsixx/smartremote/releases/latest";
pub const RELEASES_URL: &str = "https://github.com/kebsixx/smartremote/releases/latest";

pub fn current() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Cek rilis terbaru di GitHub. Ok(Some(v)) bila ada versi lebih baru.
pub fn check_now() -> Result<Option<String>, String> {
    let body = https_get(HOST, PATH)?;
    let v: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("JSON tidak valid: {e}"))?;
    let tag = v["tag_name"].as_str().ok_or("tag_name tidak ada")?;
    let latest = tag.trim_start_matches('v');
    Ok(if newer(latest, current()) { Some(latest.to_string()) } else { None })
}

fn https_get(host: &str, path: &str) -> Result<String, String> {
    let tcp = TcpStream::connect((host, 443)).map_err(|e| format!("koneksi gagal: {e}"))?;
    let tls = native_tls::TlsConnector::new().map_err(|e| e.to_string())?;
    let mut s = tls.connect(host, tcp).map_err(|e| format!("TLS gagal: {e}"))?;
    let req = format!(
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: SmartRemote/{}\r\nAccept: application/vnd.github+json\r\nConnection: close\r\n\r\n",
        current()
    );
    s.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    let mut raw = Vec::new();
    s.read_to_end(&mut raw).map_err(|e| e.to_string())?;
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("respons tidak lengkap")?;
    let head = String::from_utf8_lossy(&raw[..split]).to_string();
    let first = head.lines().next().unwrap_or("");
    if !first.contains(" 200") {
        return Err(format!("HTTP: {first}"));
    }
    let body = decode_body(&head, &raw[split + 4..]);
    String::from_utf8(body).map_err(|e| e.to_string())
}

fn decode_body(head: &str, body: &[u8]) -> Vec<u8> {
    if !head.to_ascii_lowercase().contains("transfer-encoding: chunked") {
        return body.to_vec();
    }
    let mut out = Vec::new();
    let mut rest = body;
    while let Some(pos) = rest.windows(2).position(|w| w == b"\r\n") {
        let size_txt = String::from_utf8_lossy(&rest[..pos]);
        let size = usize::from_str_radix(size_txt.trim().split(';').next().unwrap_or(""), 16).unwrap_or(0);
        if size == 0 {
            break;
        }
        let start = pos + 2;
        if rest.len() < start + size {
            break;
        }
        out.extend_from_slice(&rest[start..start + size]);
        rest = &rest[(start + size + 2).min(rest.len())..];
    }
    out
}

/// Bandingkan versi numerik "1.2.3", mengabaikan sufiks.
pub fn newer(a: &str, b: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        s.split('.')
            .map(|x| x.trim_start_matches(|c: char| !c.is_ascii_digit()).parse().unwrap_or(0))
            .collect()
    };
    let (pa, pb) = (parse(a), parse(b));
    for i in 0..pa.len().max(pb.len()) {
        let (x, y) = (pa.get(i).copied().unwrap_or(0), pb.get(i).copied().unwrap_or(0));
        if x != y {
            return x > y;
        }
    }
    false
}

pub fn open_releases() {
    let _ = std::process::Command::new("explorer").arg(RELEASES_URL).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_compare() {
        assert!(newer("1.0.1", "1.0.0"));
        assert!(newer("1.1", "1.0.9"));
        assert!(newer("2.0.0", "1.9.9"));
        assert!(!newer("1.0.0", "1.0.0"));
        assert!(!newer("0.9.9", "1.0.0"));
    }

    #[test]
    fn chunked_body() {
        let body = b"5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n";
        assert_eq!(decode_body("Transfer-Encoding: chunked", body), b"hello world");
        assert_eq!(decode_body("Content-Length: 5", b"plain"), b"plain");
    }
}
