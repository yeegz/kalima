//! A website's own icon, for takes in a browser tab: the pill's destination
//! chip, Home's history and the per-site styles show the site instead of the
//! browser.
//!
//! Browsers keep their icon caches where macOS doesn't let other apps read,
//! so Kalima asks the site for its `/favicon.ico` itself: once per site, with
//! no cookies, and keeps it on disk as a 64 px PNG. Nothing else is sent; a
//! site without one keeps the browser's icon.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;
use tauri::AppHandle;

/// Icons by host; `None` remembers a site that has none (until a relaunch).
static ICONS: Mutex<Option<HashMap<String, Option<Vec<u8>>>>> = Mutex::new(None);
/// Hosts being fetched, so two takes don't ask twice.
static FETCHING: Mutex<Vec<String>> = Mutex::new(Vec::new());

const MAX_BYTES: usize = 256 * 1024;
const TIMEOUT: Duration = Duration::from_secs(4);

/// A public host safe to use as a file name and in an address: letters, digits,
/// dots and dashes, at least one dot, and never a private/intranet host or raw IP.
fn clean_host(host: &str) -> Option<String> {
    let host = host.trim().to_lowercase();
    let private_suffix = [
        ".local",
        ".internal",
        ".lan",
        ".home",
        ".corp",
        ".localhost",
    ]
    .iter()
    .any(|s| host.ends_with(s));
    let is_ip = host.parse::<std::net::IpAddr>().is_ok();
    let ok = !host.is_empty()
        && host.len() <= 253
        && host.contains('.')
        && !host.starts_with('.')
        && !host.ends_with('.')
        && !host.contains("..")
        && !private_suffix
        && !is_ip
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-');
    ok.then_some(host)
}

fn dir(app: &AppHandle) -> Option<PathBuf> {
    Some(crate::portable::app_data_dir(app).ok()?.join("favicons"))
}

/// The icon already kept for `host`, from memory or disk.
pub fn cached(app: &AppHandle, host: &str) -> Option<Vec<u8>> {
    let host = clean_host(host)?;
    let mut cache = ICONS.lock().ok()?;
    let icons = cache.get_or_insert_with(HashMap::new);
    if let Some(icon) = icons.get(&host) {
        return icon.clone();
    }
    let path = dir(app)?.join(format!("{host}.png"));
    let png = std::fs::read(path).ok()?;
    icons.insert(host, Some(png.clone()));
    Some(png)
}

/// Fetches `host`'s icon in the background, unless it's kept or on its way;
/// `then` runs with it once it's on disk.
pub fn fetch<F>(app: &AppHandle, host: &str, then: F)
where
    F: FnOnce(Vec<u8>) + Send + 'static,
{
    if !crate::settings::get_settings(app).fetch_website_icons {
        return;
    }
    let Some(host) = clean_host(host) else {
        return;
    };
    if ICONS
        .lock()
        .ok()
        .and_then(|c| c.as_ref().map(|m| m.contains_key(&host)))
        .unwrap_or(false)
    {
        return;
    }
    {
        let Ok(mut busy) = FETCHING.lock() else {
            return;
        };
        if busy.contains(&host) {
            return;
        }
        busy.push(host.clone());
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let png = download(&host).await;
        if let Ok(mut busy) = FETCHING.lock() {
            busy.retain(|h| h != &host);
        }
        if let Ok(mut cache) = ICONS.lock() {
            cache
                .get_or_insert_with(HashMap::new)
                .insert(host.clone(), png.clone());
        }
        let Some(png) = png else {
            let host = crate::utils::redact_text(&host);
            log::debug!("No icon for {host}; the browser's stays");
            return;
        };
        if let Some(dir) = dir(&app) {
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(dir.join(format!("{host}.png")), &png);
        }
        then(png);
    });
}

async fn download(host: &str) -> Option<Vec<u8>> {
    let client = reqwest::Client::builder()
        .timeout(TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("Kalima")
        .build()
        .ok()?;
    let response = client
        .get(format!("https://{host}/favicon.ico"))
        .send()
        .await
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    if response
        .content_length()
        .is_some_and(|len| len as usize > MAX_BYTES)
    {
        return None;
    }
    let bytes = response.bytes().await.ok()?;
    if bytes.is_empty() || bytes.len() > MAX_BYTES {
        return None;
    }
    to_png(&bytes)
}

/// Any image macOS can read (ICO, PNG, SVG…), drawn as a 64 px PNG.
#[cfg(target_os = "macos")]
fn to_png(bytes: &[u8]) -> Option<Vec<u8>> {
    use objc2::AllocAnyThread;
    use objc2_app_kit::NSImage;
    use objc2_foundation::NSData;
    let data = NSData::with_bytes(bytes);
    let image = NSImage::initWithData(NSImage::alloc(), &data)?;
    crate::frontmost::png(&image)
}

/// Extracts a valid PNG image directly from a raw PNG response or from an ICO
/// container that embeds a PNG icon entry (common across modern websites).
/// Used on Windows and Linux without pulling in native image toolkits.
#[allow(dead_code)]
fn extract_png_from_bytes(bytes: &[u8]) -> Option<Vec<u8>> {
    const PNG_SIG: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
    if bytes.len() >= 24 && &bytes[..8] == PNG_SIG {
        return Some(bytes.to_vec());
    }
    // ICO header: 2 bytes reserved (0), 2 bytes type (1 = ICO), 2 bytes count.
    if bytes.len() >= 22 && bytes[0..4] == [0, 0, 1, 0] {
        let count = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
        let max_entries = count.min(32);
        let mut best: Option<&[u8]> = None;
        for i in 0..max_entries {
            let entry = 6 + i * 16;
            if entry + 16 > bytes.len() {
                break;
            }
            let size = u32::from_le_bytes([
                bytes[entry + 8],
                bytes[entry + 9],
                bytes[entry + 10],
                bytes[entry + 11],
            ]) as usize;
            let offset = u32::from_le_bytes([
                bytes[entry + 12],
                bytes[entry + 13],
                bytes[entry + 14],
                bytes[entry + 15],
            ]) as usize;
            if size >= 24
                && offset
                    .checked_add(size)
                    .is_some_and(|end| end <= bytes.len())
            {
                let slice = &bytes[offset..offset + size];
                if &slice[..8] == PNG_SIG && best.map_or(true, |b| slice.len() > b.len()) {
                    best = Some(slice);
                }
            }
        }
        return best.map(|s| s.to_vec());
    }
    None
}

#[cfg(not(target_os = "macos"))]
fn to_png(bytes: &[u8]) -> Option<Vec<u8>> {
    extract_png_from_bytes(bytes)
}

#[cfg(test)]
mod tests {
    use super::{clean_host, extract_png_from_bytes};

    #[test]
    fn only_plain_hosts_become_file_names() {
        assert_eq!(
            clean_host("Mail.Google.com"),
            Some("mail.google.com".into())
        );
        assert_eq!(clean_host("localhost"), None);
        assert_eq!(clean_host("jira.internal"), None);
        assert_eq!(clean_host("router.local"), None);
        assert_eq!(clean_host("app.localhost"), None);
        assert_eq!(clean_host("192.168.1.1"), None);
        assert_eq!(clean_host("../etc/passwd"), None);
        assert_eq!(clean_host("a..b.com"), None);
        assert_eq!(clean_host("evil.com/x"), None);
        assert_eq!(clean_host("evil.com:8080"), None);
    }

    #[test]
    fn cross_platform_favicon_extracts_png_and_ico_embedded_png() {
        let mut raw_png = b"\x89PNG\r\n\x1a\n".to_vec();
        raw_png.extend_from_slice(&[0u8; 32]);
        assert_eq!(extract_png_from_bytes(&raw_png), Some(raw_png.clone()));

        // Build minimal 1-entry ICO wrapping raw_png at offset 22.
        let mut ico = vec![0, 0, 1, 0, 1, 0];
        ico.extend_from_slice(&[32, 32, 0, 0, 1, 0, 32, 0]);
        ico.extend_from_slice(&(raw_png.len() as u32).to_le_bytes());
        ico.extend_from_slice(&22u32.to_le_bytes());
        ico.extend_from_slice(&raw_png);
        assert_eq!(extract_png_from_bytes(&ico), Some(raw_png));

        assert_eq!(extract_png_from_bytes(b"<html>not an icon</html>"), None);
    }
}
