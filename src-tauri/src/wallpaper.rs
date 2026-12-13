//! The Windows desktop wallpaper, for the liquid glass of widgets: a widget window cannot
//! see the desktop behind it (it is outside the page), so the front draws the wallpaper
//! itself, at the widget's place on its screen, and refracts it with an SVG filter.
//!
//! The wallpaper is served by the `dbwall` protocol, which gives access to that one file
//! only, whatever the request asks for. It is served scaled down to the largest screen
//! and re-encoded as JPEG (cached next to the config): every widget decodes it, and a 4K
//! original would cost each of them about 33 MB.

use std::path::PathBuf;
use std::time::UNIX_EPOCH;

use serde::Serialize;
use tauri::http::{Response, StatusCode, header};
use tauri::{Monitor, Runtime, WebviewWindow};
use ts_rs::TS;

/// Name of the protocol serving the wallpaper (`http://dbwall.localhost/` on Windows).
pub const SCHEME: &str = "dbwall";

/// How Windows lays the wallpaper on a screen (Settings › Personalisation › Background).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Fit {
    /// Covers the screen, cropped, centred.
    Fill,
    /// Whole image inside the screen, the background colour around it.
    Fit,
    Stretch,
    /// Natural size, centred.
    Center,
    /// Natural size, repeated from the top left.
    Tile,
    /// Covers every screen at once.
    Span,
}

/// `WallpaperStyle` and `TileWallpaper` of `HKCU\Control Panel\Desktop`.
pub fn fit_from(style: &str, tile: &str) -> Fit {
    match (style.trim(), tile.trim()) {
        ("0", "1") => Fit::Tile,
        ("0", _) => Fit::Center,
        ("2", _) => Fit::Stretch,
        ("6", _) => Fit::Fit,
        ("22", _) => Fit::Span,
        _ => Fit::Fill,
    }
}

/// `"r g b"` (as `HKCU\Control Panel\Colors\Background` stores it) as `#rrggbb`.
pub fn color_from(rgb: &str) -> Option<String> {
    let parts: Vec<u8> = rgb
        .split_whitespace()
        .map(|p| p.parse().ok())
        .collect::<Option<_>>()?;
    let [r, g, b] = parts.as_slice() else {
        return None;
    };
    Some(format!("#{r:02x}{g:02x}{b:02x}"))
}

/// MIME type of an image from its first bytes (Windows' own copy, `TranscodedWallpaper`,
/// has no extension).
pub fn sniff(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0xFF, 0xD8, 0xFF, ..] => Some("image/jpeg"),
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [b'B', b'M', ..] => Some("image/bmp"),
        [b'G', b'I', b'F', ..] => Some("image/gif"),
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => Some("image/webp"),
        _ => None,
    }
}

/// A rectangle in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, TS)]
#[ts(export)]
pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// What a widget needs to draw the wallpaper behind it.
#[derive(Debug, Clone, PartialEq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WallpaperInfo {
    /// Where to load the image (changes with the file, so a new wallpaper is reloaded);
    /// `None` without a wallpaper image (solid colour): the widget keeps the acrylic.
    pub url: Option<String>,
    pub fit: Fit,
    pub color: String,
    /// The screen the widget is on, and every screen together (for `Span`).
    pub monitor: Bounds,
    pub desktop: Bounds,
    /// The widget window's top-left corner.
    pub window: Bounds,
}

/// The wallpaper file, if there is one and it exists.
fn current_path() -> Option<PathBuf> {
    let path = PathBuf::from(win::wallpaper_path()?);
    path.is_file().then_some(path)
}

fn bounds_of(monitor: &Monitor) -> Bounds {
    let (p, s) = (monitor.position(), monitor.size());
    Bounds {
        x: f64::from(p.x),
        y: f64::from(p.y),
        width: f64::from(s.width),
        height: f64::from(s.height),
    }
}

fn union(all: &[Bounds]) -> Option<Bounds> {
    let first = *all.first()?;
    let (mut left, mut top) = (first.x, first.y);
    let (mut right, mut bottom) = (first.x + first.width, first.y + first.height);
    for b in all {
        left = left.min(b.x);
        top = top.min(b.y);
        right = right.max(b.x + b.width);
        bottom = bottom.max(b.y + b.height);
    }
    Some(Bounds {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    })
}

/// The wallpaper and where the calling widget window sits.
#[tauri::command]
pub fn wallpaper_info<R: Runtime>(window: WebviewWindow<R>) -> Option<WallpaperInfo> {
    let position = window.outer_position().ok()?;
    let size = window.outer_size().ok()?;
    let monitor = window.current_monitor().ok().flatten()?;
    let all: Vec<Bounds> = window
        .available_monitors()
        .map(|m| m.iter().map(bounds_of).collect())
        .unwrap_or_default();
    let path = current_path();
    let version = path
        .as_ref()
        .and_then(|p| p.metadata().ok())
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    let base = if cfg!(windows) {
        format!("http://{SCHEME}.localhost/")
    } else {
        format!("{SCHEME}://localhost/")
    };
    let monitor_bounds = bounds_of(&monitor);
    Some(WallpaperInfo {
        url: path.map(|_| format!("{base}wallpaper?v={version}")),
        fit: fit_from(
            &win::desktop_value("WallpaperStyle").unwrap_or_default(),
            &win::desktop_value("TileWallpaper").unwrap_or_default(),
        ),
        color: win::background_color()
            .and_then(|c| color_from(&c))
            .unwrap_or_else(|| "#000000".into()),
        monitor: monitor_bounds,
        desktop: union(&all).unwrap_or(monitor_bounds),
        window: Bounds {
            x: f64::from(position.x),
            y: f64::from(position.y),
            width: f64::from(size.width),
            height: f64::from(size.height),
        },
    })
}

/// Where the scaled-down copies of the wallpaper are kept.
pub struct WallpaperCache(pub PathBuf);

impl WallpaperCache {
    pub fn in_config_dir(config_dir: &std::path::Path) -> Self {
        Self(config_dir.join("cache"))
    }
}

/// `width × height` scaled down (never up) to fit within `max`, keeping its proportions.
pub fn fit_within(width: u32, height: u32, max: (u32, u32)) -> (u32, u32) {
    if width <= max.0 && height <= max.1 {
        return (width, height);
    }
    let ratio = (f64::from(max.0) / f64::from(width)).min(f64::from(max.1) / f64::from(height));
    (
        ((f64::from(width) * ratio).round() as u32).max(1),
        ((f64::from(height) * ratio).round() as u32).max(1),
    )
}

/// JPEG quality of the scaled-down copy: the glass blurs it slightly anyway.
const QUALITY: u8 = 85;

/// The wallpaper scaled down to fit `max` as a JPEG, from the cache or made now (and
/// cached, older copies removed). `None` when the image cannot be read.
fn scaled_down(
    path: &std::path::Path,
    cache: &std::path::Path,
    max: (u32, u32),
) -> Option<Vec<u8>> {
    let version = path
        .metadata()
        .ok()?
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_secs();
    let name = format!("wallpaper-{version}-{}x{}.jpg", max.0, max.1);
    let cached = cache.join(&name);
    if let Ok(bytes) = std::fs::read(&cached) {
        return Some(bytes);
    }
    let image = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?;
    let (w, h) = fit_within(image.width(), image.height(), max);
    let image = if (w, h) == (image.width(), image.height()) {
        image
    } else {
        image.resize_exact(w, h, image::imageops::FilterType::Triangle)
    };
    let mut bytes = Vec::new();
    image
        .to_rgb8()
        .write_with_encoder(image::codecs::jpeg::JpegEncoder::new_with_quality(
            &mut bytes, QUALITY,
        ))
        .ok()?;
    if std::fs::create_dir_all(cache).is_ok() {
        if let Ok(entries) = std::fs::read_dir(cache) {
            for entry in entries.flatten() {
                let file = entry.file_name().to_string_lossy().into_owned();
                if file.starts_with("wallpaper-") && file != name {
                    let _ = std::fs::remove_file(entry.path());
                }
            }
        }
        let _ = std::fs::write(&cached, &bytes);
    }
    Some(bytes)
}

/// Answers a `dbwall` request with the current wallpaper, whatever the path asked: scaled
/// down to fit `max` (the largest screen, physical pixels), or as is if that fails.
pub fn serve(cache: &std::path::Path, max: (u32, u32)) -> Response<Vec<u8>> {
    let image = current_path().and_then(|p| {
        scaled_down(&p, cache, max)
            .map(|bytes| (bytes, "image/jpeg"))
            .or_else(|| {
                let bytes = std::fs::read(&p).ok()?;
                sniff(&bytes).map(|mime| (bytes, mime))
            })
    });
    match image {
        Some((bytes, mime)) => Response::builder()
            .header(header::CONTENT_TYPE, mime)
            .header(header::CACHE_CONTROL, "max-age=31536000, immutable")
            .body(bytes)
            .expect("a static response"),
        None => Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Vec::new())
            .expect("a static response"),
    }
}

#[cfg(windows)]
mod win {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETDESKWALLPAPER, SystemParametersInfoW,
    };

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    fn until_nul(buffer: &[u16]) -> String {
        let len = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
        String::from_utf16_lossy(&buffer[..len])
    }

    pub fn wallpaper_path() -> Option<String> {
        let mut buffer = [0u16; 1024];
        // SAFETY: the buffer is valid for its length, in characters.
        let ok = unsafe {
            SystemParametersInfoW(
                SPI_GETDESKWALLPAPER,
                buffer.len() as u32,
                buffer.as_mut_ptr().cast(),
                0,
            )
        };
        let path = until_nul(&buffer);
        (ok != 0 && !path.trim().is_empty()).then_some(path)
    }

    fn user_string(key: &str, value: &str) -> Option<String> {
        let (key, value) = (wide(key), wide(value));
        let mut buffer = [0u16; 64];
        let mut size = (buffer.len() * 2) as u32;
        // SAFETY: the buffer and its size are valid for the call; the values are short.
        let status = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buffer.as_mut_ptr().cast(),
                &mut size,
            )
        };
        (status == 0).then(|| until_nul(&buffer))
    }

    pub fn desktop_value(name: &str) -> Option<String> {
        user_string(r"Control Panel\Desktop", name)
    }

    pub fn background_color() -> Option<String> {
        user_string(r"Control Panel\Colors", "Background")
    }
}

#[cfg(not(windows))]
mod win {
    pub fn wallpaper_path() -> Option<String> {
        None
    }
    pub fn desktop_value(_name: &str) -> Option<String> {
        None
    }
    pub fn background_color() -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_fit_like_windows_writes_it() {
        assert_eq!(fit_from("10", "0"), Fit::Fill);
        assert_eq!(fit_from("6", "0"), Fit::Fit);
        assert_eq!(fit_from("2", "0"), Fit::Stretch);
        assert_eq!(fit_from("0", "0"), Fit::Center);
        assert_eq!(fit_from("0", "1"), Fit::Tile);
        assert_eq!(fit_from("22", "0"), Fit::Span);
        assert_eq!(fit_from("", ""), Fit::Fill);
    }

    #[test]
    fn reads_the_background_colour() {
        assert_eq!(color_from("0 99 177").as_deref(), Some("#0063b1"));
        assert_eq!(color_from("255 255"), None);
        assert_eq!(color_from("a b c"), None);
    }

    #[test]
    fn recognises_image_files_by_their_first_bytes() {
        assert_eq!(sniff(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("image/jpeg"));
        assert_eq!(sniff(b"\x89PNG\r\n"), Some("image/png"));
        assert_eq!(sniff(b"RIFF\0\0\0\0WEBPVP8"), Some("image/webp"));
        assert_eq!(sniff(b"<svg"), None);
    }

    #[test]
    fn scales_down_to_fit_but_never_up() {
        assert_eq!(fit_within(3840, 2160, (1920, 1080)), (1920, 1080));
        assert_eq!(fit_within(3840, 1600, (2560, 1440)), (2560, 1067));
        assert_eq!(fit_within(1280, 720, (2560, 1440)), (1280, 720));
    }

    #[test]
    fn makes_and_caches_a_scaled_down_jpeg() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("wall.png");
        image::RgbImage::from_pixel(400, 200, image::Rgb([30, 90, 160]))
            .save(&source)
            .unwrap();
        let cache = dir.path().join("cache");
        let bytes = scaled_down(&source, &cache, (100, 100)).unwrap();
        assert_eq!(sniff(&bytes), Some("image/jpeg"));
        let decoded = image::load_from_memory(&bytes).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (100, 50));
        // Cached: one file, read back as is.
        assert_eq!(std::fs::read_dir(&cache).unwrap().count(), 1);
        assert_eq!(scaled_down(&source, &cache, (100, 100)).unwrap(), bytes);
    }

    #[test]
    fn spans_every_screen() {
        let a = Bounds {
            x: 0.0,
            y: 0.0,
            width: 1920.0,
            height: 1080.0,
        };
        let b = Bounds {
            x: 1920.0,
            y: -200.0,
            width: 2560.0,
            height: 1440.0,
        };
        assert_eq!(
            union(&[a, b]),
            Some(Bounds {
                x: 0.0,
                y: -200.0,
                width: 4480.0,
                height: 1440.0
            })
        );
    }

    /// Reads the real wallpaper settings of the machine; only checks it does not crash.
    #[test]
    fn reading_the_wallpaper_settings_is_safe() {
        let path = win::wallpaper_path();
        eprintln!(
            "wallpaper: {path:?}, style {:?}, tile {:?}, colour {:?}",
            win::desktop_value("WallpaperStyle"),
            win::desktop_value("TileWallpaper"),
            win::background_color()
        );
    }
}
