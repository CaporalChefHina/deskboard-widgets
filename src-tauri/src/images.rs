//! Images pasted or dropped into a task description. They are copied into the `images`
//! folder next to `config.json` and served to the widgets by the `dbimg` protocol, so a
//! description refers to them as `deskboard-image:<name>` and keeps working offline.

use std::path::{Path, PathBuf};

use base64::Engine;
use tauri::http::{Response, StatusCode, header};
use tauri::{AppHandle, Manager};

use crate::error::{AppError, AppResult, ErrorCode};

/// Name of the protocol serving the images (`http://dbimg.localhost/<name>` on Windows).
pub const SCHEME: &str = "dbimg";
/// Larger images are refused: a description is not a photo album.
pub const MAX_BYTES: usize = 10 * 1024 * 1024;

/// Folder holding the images.
pub struct ImagesDir(pub PathBuf);

impl ImagesDir {
    pub fn in_config_dir(config_dir: &Path) -> Self {
        Self(config_dir.join("images"))
    }
}

/// File extension for an image MIME type Deskboard accepts.
pub fn extension_for(mime: &str) -> Option<&'static str> {
    match mime {
        "image/png" => Some("png"),
        "image/jpeg" => Some("jpg"),
        "image/gif" => Some("gif"),
        "image/webp" => Some("webp"),
        _ => None,
    }
}

fn mime_for(extension: &str) -> Option<&'static str> {
    match extension {
        "png" => Some("image/png"),
        "jpg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        _ => None,
    }
}

/// Whether `name` is one Deskboard wrote: a UUID and a known extension, nothing else (no
/// path separators, so a request cannot reach outside the folder).
pub fn is_valid_name(name: &str) -> bool {
    let Some((stem, extension)) = name.rsplit_once('.') else {
        return false;
    };
    mime_for(extension).is_some() && uuid::Uuid::parse_str(stem).is_ok() && stem.len() == 36
}

/// The bytes and extension of a `data:image/…;base64,…` URL.
pub fn decode_data_url(data_url: &str) -> AppResult<(Vec<u8>, &'static str)> {
    let invalid = |detail: &str| AppError::with_detail(ErrorCode::ImageInvalid, detail);
    let rest = data_url
        .strip_prefix("data:")
        .ok_or_else(|| invalid("not a data URL"))?;
    let (meta, payload) = rest.split_once(',').ok_or_else(|| invalid("no payload"))?;
    let mime = meta
        .strip_suffix(";base64")
        .ok_or_else(|| invalid("not base64"))?;
    let extension = extension_for(mime).ok_or_else(|| invalid(mime))?;
    if payload.len() > MAX_BYTES * 4 / 3 + 4 {
        return Err(invalid("too large"));
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(payload)
        .map_err(|e| invalid(&e.to_string()))?;
    if bytes.len() > MAX_BYTES {
        return Err(invalid("too large"));
    }
    Ok((bytes, extension))
}

/// Saves an image given as a data URL; returns its name.
#[tauri::command]
pub fn save_image(app: AppHandle, data_url: String) -> AppResult<String> {
    let (bytes, extension) = decode_data_url(&data_url)?;
    let dir = &app.state::<ImagesDir>().0;
    let write = |e: std::io::Error| AppError::with_detail(ErrorCode::ImageWrite, e.to_string());
    std::fs::create_dir_all(dir).map_err(write)?;
    let name = format!("{}.{extension}", uuid::Uuid::new_v4());
    std::fs::write(dir.join(&name), bytes).map_err(write)?;
    Ok(name)
}

/// Answers a `dbimg` request: the image named by the path, or 404.
pub fn serve(dir: &Path, path: &str) -> Response<Vec<u8>> {
    let name = path.trim_start_matches('/');
    let found = is_valid_name(name)
        .then(|| std::fs::read(dir.join(name)).ok())
        .flatten();
    let (Some(bytes), Some(mime)) = (found, name.rsplit_once('.').and_then(|(_, e)| mime_for(e)))
    else {
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .body(Vec::new())
            .expect("a static response");
    };
    Response::builder()
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, "max-age=31536000, immutable")
        .body(bytes)
        .expect("a static response")
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG_1PX: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";

    #[test]
    fn decodes_a_png_data_url() {
        let (bytes, extension) = decode_data_url(PNG_1PX).unwrap();
        assert_eq!(extension, "png");
        assert_eq!(&bytes[1..4], b"PNG");
    }

    #[test]
    fn refuses_what_is_not_an_accepted_image() {
        for url in [
            "data:text/html;base64,PGI+",
            "data:image/svg+xml;base64,PHN2Zz4=",
            "data:image/png,raw",
            "https://example.com/a.png",
            "data:image/png;base64,***",
        ] {
            assert_eq!(
                decode_data_url(url).unwrap_err().code,
                ErrorCode::ImageInvalid,
                "{url}"
            );
        }
    }

    #[test]
    fn serves_only_names_it_wrote() {
        assert!(is_valid_name("0b7e4c1a-2f3d-4e5a-9c8b-7a6d5e4f3c2b.png"));
        for name in [
            "../config.json",
            "0b7e4c1a-2f3d-4e5a-9c8b-7a6d5e4f3c2b.svg",
            "..\\0b7e4c1a-2f3d-4e5a-9c8b-7a6d5e4f3c2b.png",
            "a.png",
        ] {
            assert!(!is_valid_name(name), "{name}");
        }
    }

    #[test]
    fn serves_a_saved_image_and_404s_the_rest() {
        let dir = tempfile::tempdir().unwrap();
        let name = "0b7e4c1a-2f3d-4e5a-9c8b-7a6d5e4f3c2b.png";
        let (bytes, _) = decode_data_url(PNG_1PX).unwrap();
        std::fs::write(dir.path().join(name), &bytes).unwrap();
        let ok = serve(dir.path(), &format!("/{name}"));
        assert_eq!(ok.status(), StatusCode::OK);
        assert_eq!(ok.body(), &bytes);
        assert_eq!(
            serve(dir.path(), "/../x.png").status(),
            StatusCode::NOT_FOUND
        );
    }
}
