//! WebView2 memory of widgets. A folded widget only shows a still picture, so its
//! webview is asked to use as little memory as it can (`MemoryUsageTargetLevel::Low`:
//! WebView2 trims its working set and may page out caches). It goes back to `Normal`
//! while it is unfolded, under the pointer or unlocked.

use tauri::{Runtime, WebviewWindow};

/// The memory target of a widget, from whether it is unfolded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Low,
    Normal,
}

impl Target {
    pub fn for_widget(unfolded: bool) -> Self {
        if unfolded { Self::Normal } else { Self::Low }
    }
}

/// Applies the memory target to a window's webview. Does nothing on a WebView2 runtime
/// too old to support it (before 114) or outside Windows.
#[cfg(windows)]
pub fn apply<R: Runtime>(window: &WebviewWindow<R>, target: Target) {
    use ::windows::core::Interface;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
        ICoreWebView2_19,
    };

    let level = match target {
        Target::Low => COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
        Target::Normal => COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    };
    let label = window.label().to_owned();
    let result = window.with_webview(move |webview| {
        // SAFETY: COM calls on the webview's own thread, where `with_webview` runs us.
        let outcome = unsafe {
            webview
                .controller()
                .CoreWebView2()
                .and_then(|core| core.cast::<ICoreWebView2_19>())
                .and_then(|core| core.SetMemoryUsageTargetLevel(level))
        };
        if let Err(e) = outcome {
            eprintln!("memory target unavailable on {label}: {e}");
        }
    });
    if let Err(e) = result {
        eprintln!("memory target not applied on {}: {e}", window.label());
    }
}

#[cfg(not(windows))]
pub fn apply<R: Runtime>(_window: &WebviewWindow<R>, _target: Target) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_unfolded_widgets_get_the_normal_target() {
        assert_eq!(Target::for_widget(false), Target::Low);
        assert_eq!(Target::for_widget(true), Target::Normal);
    }
}
