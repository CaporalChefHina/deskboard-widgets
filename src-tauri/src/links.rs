//! Which URLs Deskboard may open. Checked again here, whatever the front sent:
//! a link or an `openUrl` action can never launch `file:`, `javascript:` or another app.

/// Mirrors `ALLOWED_SCHEMES` in `src/lib/links/schemes.ts`.
pub const ALLOWED_SCHEMES: [&str; 6] = ["http", "https", "notion", "discord", "steam", "linear"];

/// The lowercase scheme of `url` if it is one of the allowed ones.
pub fn allowed_scheme(url: &str) -> Option<&'static str> {
    let url = url.trim();
    let (scheme, rest) = url.split_once(':')?;
    if rest.is_empty() {
        return None;
    }
    let scheme = scheme.to_ascii_lowercase();
    ALLOWED_SCHEMES.into_iter().find(|s| *s == scheme)
}

/// Opens a link with the default app for its scheme, after checking the scheme.
#[tauri::command]
pub fn open_url(app: tauri::AppHandle, url: String) -> crate::error::AppResult<()> {
    use crate::error::{AppError, ErrorCode};
    use tauri_plugin_opener::OpenerExt;

    if allowed_scheme(&url).is_none() {
        return Err(AppError::with_detail(ErrorCode::UrlNotAllowed, url));
    }
    app.opener()
        .open_url(url.trim(), None::<&str>)
        .map_err(|e| AppError::with_detail(ErrorCode::OpenFailed, e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_the_spec_schemes() {
        for url in [
            "https://example.com",
            "http://localhost:3000",
            "notion://www.notion.so/x",
            "discord://discord.com/channels/1",
            "steam://run/570",
            "linear://team/issue/1",
            "  HTTPS://EXAMPLE.COM ",
        ] {
            assert!(allowed_scheme(url).is_some(), "{url}");
        }
    }

    #[test]
    fn refuses_everything_else() {
        for url in [
            "javascript:alert(1)",
            "file:///C:/Windows/System32/cmd.exe",
            "ms-settings:privacy",
            "data:text/html,x",
            "vscode://file/x",
            "C:\\Windows\\notepad.exe",
            "https:",
            "",
            "no scheme",
        ] {
            assert!(allowed_scheme(url).is_none(), "{url}");
        }
    }
}
