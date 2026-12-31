use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};

const HOST: &str = "api.github.com";
const PATH: &str = "/repos/kebsixx/smartremote/releases/latest";
#[cfg(not(target_os = "android"))]
const ASSET: &str = "SmartRemotePlus-Portable.exe";
#[cfg(target_os = "android")]
const ASSET: &str = "SmartRemotePlus-android.apk";
#[allow(dead_code)] // dipakai jalur Android
const RELEASE_URL: &str = "https://github.com/kebsixx/smartremote/releases/latest";
const CHANGELOG: &str = include_str!("../CHANGELOG.md");

/// Entri changelog (versi, poin) terbaru dulu, dalam bahasa yang dipilih.
pub fn changelog(en: bool) -> Vec<(String, Vec<String>)> {
    let prefix = if en { "en: " } else { "id: " };
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for line in CHANGELOG.lines() {
        let line = line.trim();
        if let Some(v) = line.strip_prefix("## ") {
            out.push((v.trim().to_string(), Vec::new()));
        } else if let Some(text) = line.strip_prefix(prefix) {
            if let Some((_, items)) = out.last_mut() {
                items.push(text.to_string());
            }
        }
    }
    out
}

/// Hasil pekerjaan latar yang dikirim ke UI.
pub enum Msg {
    Checked(Result<Option<String>, String>),
    Downloaded(Result<PathBuf, String>),
}

pub fn current() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Cek rilis terbaru di GitHub. Ok(Some(v)) bila ada versi lebih baru.
pub fn check_now() -> Result<Option<String>, String> {
    // API GitHub tanpa token rawan rate-limit (HTTP 403 per IP); fallback ke
    // redirect /releases/latest yang tidak kena limit API.
    let tag = match latest_tag() {
        Ok(t) => t,
        Err(_) => redirect_tag()?,
    };
    let latest = tag.trim_start_matches('v');
    Ok(if newer(latest, current()) { Some(latest.to_string()) } else { None })
}

fn redirect_tag() -> Result<String, String> {
    let repo = PATH.trim_start_matches("/repos/");
    let url = format!("https://github.com/{repo}/releases/latest");
    let (_, final_url) = https_get_follow_url(&url, "text/html")?;
    let tag = final_url
        .rsplit_once("/tag/")
        .map(|(_, t)| t)
        .ok_or("tag tidak ditemukan di redirect")?;
    let tag = tag.split(['?', '#', '/']).next().unwrap_or(tag).trim();
    if tag.is_empty() {
        return Err("tag kosong".to_string());
    }
    Ok(tag.to_string())
}

fn latest_release() -> Result<serde_json::Value, String> {
    let (status, _, body) = https_get(HOST, PATH, "application/vnd.github+json")?;
    if status != 200 {
        return Err(format!("HTTP {status}"));
    }
    serde_json::from_slice(&body).map_err(|e| format!("JSON tidak valid: {e}"))
}

fn latest_tag() -> Result<String, String> {
    let v = latest_release()?;
    v["tag_name"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| "tag_name tidak ada".to_string())
}

/// Unduh build terbaru (exe di desktop, APK di Android) ke folder sementara.
pub fn download_now() -> Result<PathBuf, String> {
    let v = latest_release()?;
    let url = v["assets"]
        .as_array()
        .ok_or("daftar aset tidak ada")?
        .iter()
        .find(|a| a["name"].as_str() == Some(ASSET))
        .and_then(|a| a["browser_download_url"].as_str())
        .ok_or("aset update tidak ditemukan")?;
    let bytes = https_get_follow(url, "application/octet-stream")?;
    if cfg!(target_os = "android") {
        if !bytes.starts_with(b"PK\x03\x04") {
            return Err("berkas unduhan bukan APK".to_string());
        }
        let dir = crate::tv::config_path()
            .parent()
            .map(|p| p.join("update"))
            .unwrap_or_else(|| std::env::temp_dir().join("SmartRemotePlus-update"));
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let dest = dir.join("SmartRemotePlus-android.apk");
        std::fs::write(&dest, bytes).map_err(|e| e.to_string())?;
        return Ok(dest);
    }
    if !bytes.starts_with(b"MZ") {
        return Err("berkas unduhan bukan exe".to_string());
    }
    let dir = std::env::temp_dir().join("SmartRemotePlus-update");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let dest = dir.join("SmartRemotePlus.exe");
    std::fs::write(&dest, bytes).map_err(|e| e.to_string())?;
    Ok(dest)
}

/// Tukar exe yang sedang berjalan dengan versi baru, lalu buka ulang.
/// Windows tidak mengizinkan menimpa exe yang berjalan, tetapi mengizinkannya di-rename.
/// Android: salin APK ke Downloads via MediaStore lalu buka installer sistem
/// (satu tap Install dari sistem tetap wajib — Android melarang install diam-diam).
pub fn install_and_restart(new_exe: &Path) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        return crate::android_bridge::install_apk(new_exe);
    }
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let old = current.with_extension("old.exe");
    let _ = std::fs::remove_file(&old);
    std::fs::rename(&current, &old).map_err(|e| format!("tidak bisa mengganti exe: {e}"))?;
    if let Err(e) = std::fs::copy(new_exe, &current) {
        let _ = std::fs::rename(&old, &current);
        return Err(format!("tidak bisa menyalin exe baru: {e}"));
    }
    let _ = std::process::Command::new(&current).spawn();
    std::process::exit(0);
}

fn split_url(url: &str) -> Result<(String, String), String> {
    let rest = url.strip_prefix("https://").ok_or("hanya https yang didukung")?;
    match rest.split_once('/') {
        Some((host, path)) => Ok((host.to_string(), format!("/{path}"))),
        None => Ok((rest.to_string(), "/".to_string())),
    }
}

fn https_get(host: &str, path: &str, accept: &str) -> Result<(u16, String, Vec<u8>), String> {
    let tcp = TcpStream::connect((host, 443)).map_err(|e| format!("koneksi gagal: {e}"))?;
    let mut s = crate::tls::connect_boxed(host, tcp)?;
    let req = format!(
        "GET {path} HTTP/1.1\r\nHost: {host}\r\nUser-Agent: SmartRemote/{}\r\nAccept: {accept}\r\nConnection: close\r\n\r\n",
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
    let status = head
        .lines()
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let body = decode_body(&head, &raw[split + 4..]);
    Ok((status, head, body))
}

fn https_get_follow(url: &str, accept: &str) -> Result<Vec<u8>, String> {
    https_get_follow_url(url, accept).map(|(body, _)| body)
}

fn https_get_follow_url(url: &str, accept: &str) -> Result<(Vec<u8>, String), String> {
    let mut url = url.to_string();
    for _ in 0..5 {
        let (host, path) = split_url(&url)?;
        let (status, head, body) = https_get(&host, &path, accept)?;
        match status {
            200 => return Ok((body, url)),
            301 | 302 | 303 | 307 | 308 => {
                let loc = head
                    .lines()
                    .find_map(|l| {
                        let (k, v) = l.split_once(':')?;
                        k.eq_ignore_ascii_case("location").then(|| v.trim().to_string())
                    })
                    .ok_or("redirect tanpa Location")?;
                url = if loc.starts_with("http") { loc } else { format!("https://{host}{loc}") };
            }
            s => return Err(format!("HTTP {s}")),
        }
    }
    Err("terlalu banyak redirect".to_string())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changelog_parses() {
        let id = changelog(false);
        let en = changelog(true);
        assert!(id.len() >= 3);
        assert_eq!(id[0].0, en[0].0);
        assert!(!id[0].1.is_empty());
        assert!(!en[0].1.is_empty());
    }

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

    #[test]
    fn url_split() {
        assert_eq!(split_url("https://github.com/a/b?c=1").unwrap(), ("github.com".to_string(), "/a/b?c=1".to_string()));
        assert_eq!(split_url("https://example.com").unwrap(), ("example.com".to_string(), "/".to_string()));
        assert!(split_url("http://example.com").is_err());
    }
}
