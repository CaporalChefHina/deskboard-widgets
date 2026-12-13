//! Window creation and lookup: the settings window and one window per widget.

use std::collections::HashMap;
use std::sync::Mutex;

use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, Monitor, Runtime, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder, Window, WindowEvent,
};

use crate::config::schema::{Settings, Widget};
use crate::config::{Config, ConfigStore, on_config_changed};
use crate::desktop;
use crate::error::{AppError, AppResult, ErrorCode};
use crate::grid::{Cell, DEFAULT_CELL};
use crate::i18n::{t, t_with};
use crate::layout::{self, Placed, Screens};
use crate::placement::Rect;

pub const SETTINGS_LABEL: &str = "settings";
const WIDGET_PREFIX: &str = "widget-";

pub fn widget_label(id: &str) -> String {
    format!("{WIDGET_PREFIX}{id}")
}

pub fn widget_id(label: &str) -> Option<&str> {
    label.strip_prefix(WIDGET_PREFIX)
}

/// Shows the settings window, creating it if needed. Only one exists at a time.
pub fn open_settings<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(SETTINGS_LABEL) {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    let lang = app.state::<ConfigStore>().get().settings.language;
    WebviewWindowBuilder::new(app, SETTINGS_LABEL, WebviewUrl::App("settings.html".into()))
        .title(format!("Deskboard — {}", t("Paramètres", lang)))
        .inner_size(800.0, 560.0)
        .min_inner_size(600.0, 420.0)
        .center()
        .build()?;
    Ok(())
}

/// Event asking a widget window to open its editor.
pub const OPEN_EDITOR_EVENT: &str = "open-editor";

/// Editor requests not yet picked up by their widget (a window still loading, e.g. a
/// widget just created). The widget reads its request when it starts.
#[derive(Default)]
pub struct EditorRequests(Mutex<HashMap<String, EditorRequest>>);

/// A request to open the editor of a widget, on `tab` (or the first tab).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct EditorRequest {
    pub tab: Option<String>,
}

impl EditorRequests {
    fn put(&self, id: &str, tab: Option<String>) {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(id.to_owned(), EditorRequest { tab });
    }

    /// The pending request of a widget, removed once read.
    pub fn take(&self, id: &str) -> Option<EditorRequest> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).remove(id)
    }
}

/// Opens the editor inside a widget, on `tab` if given. There is no separate
/// configuration window: the widget edits itself.
pub fn open_widget_config(app: &AppHandle, id: &str, tab: Option<&str>) -> AppResult<()> {
    let config = app.state::<ConfigStore>().get();
    if !config.widgets.iter().any(|w| w.id == id) {
        return Err(AppError::with_detail(ErrorCode::WidgetNotFound, id));
    }
    let tab = tab
        .filter(|t| !t.is_empty() && t.chars().all(|c| c.is_ascii_alphanumeric()))
        .map(str::to_owned);
    app.state::<EditorRequests>().put(id, tab);
    if let Err(e) = tauri::Emitter::emit_to(app, widget_label(id), OPEN_EDITOR_EVENT, ()) {
        eprintln!("could not ask {id} to open its editor: {e}");
    }
    Ok(())
}

/// A widget name without its inline markdown marks, for the window title.
pub fn plain_title(name: &str) -> String {
    name.chars()
        .filter(|c| !matches!(c, '*' | '~' | '`'))
        .collect()
}

/// Replaces a widget's content and settings. Its position and size stay as they are:
/// the grid owns them (resizing, drag and drop).
pub fn update_widget(app: &AppHandle, widget: Widget) -> AppResult<Config> {
    let store = app.state::<ConfigStore>();
    let mut found = false;
    let saved = store.update(|config| {
        if let Some(current) = config.widgets.iter_mut().find(|w| w.id == widget.id) {
            let mut next = widget.clone();
            next.size = current.size;
            next.window.x = current.window.x;
            next.window.y = current.window.y;
            crate::tickets::keep_ticket_links(current, &mut next);
            *current = next;
            found = true;
        }
    })?;
    if !found {
        return Err(AppError::with_detail(ErrorCode::WidgetNotFound, &widget.id));
    }
    on_config_changed(app, &saved);
    if let Some(window) = app.get_webview_window(&widget_label(&widget.id)) {
        let _ = window.set_title(&plain_title(&widget.name));
    }
    Ok(saved)
}

fn work_area(monitor: &Monitor) -> Rect {
    let scale = monitor.scale_factor();
    let area = monitor.work_area();
    Rect::new(
        f64::from(area.position.x) / scale,
        f64::from(area.position.y) / scale,
        f64::from(area.size.width) / scale,
        f64::from(area.size.height) / scale,
    )
}

/// Work areas of every screen and of the primary one, in logical pixels.
fn screens<R: Runtime>(app: &AppHandle<R>) -> (Vec<Rect>, Rect) {
    let all: Vec<Rect> = app
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .map(work_area)
        .collect();
    let primary = app
        .primary_monitor()
        .ok()
        .flatten()
        .map(|m| work_area(&m))
        .or_else(|| all.first().copied())
        .unwrap_or(Rect::new(0.0, 0.0, 1280.0, 720.0));
    (all, primary)
}

/// Current grid cell, resolved at startup and whenever the settings change.
pub struct GridState(Mutex<Cell>);

impl Default for GridState {
    fn default() -> Self {
        Self(Mutex::new(DEFAULT_CELL))
    }
}

pub fn current_cell<R: Runtime>(app: &AppHandle<R>) -> Cell {
    *app.state::<GridState>()
        .0
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

/// The desktop icon cell when `grid.auto` is on and readable, else the manual one.
fn resolve_cell<R: Runtime>(app: &AppHandle<R>, settings: &Settings) -> Cell {
    if settings.grid.auto {
        let scale = app
            .primary_monitor()
            .ok()
            .flatten()
            .map_or(1.0, |m| m.scale_factor());
        if let Some(cell) = desktop::detect_cell(scale) {
            return cell;
        }
    }
    settings.grid.manual_cell()
}

fn refresh_cell<R: Runtime>(app: &AppHandle<R>, settings: &Settings) -> Cell {
    let cell = resolve_cell(app, settings);
    *app.state::<GridState>()
        .0
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = cell;
    cell
}

pub fn screen_set<R: Runtime>(app: &AppHandle<R>) -> Screens {
    let (all, primary) = screens(app);
    Screens { all, primary }
}

pub fn placed(widget: &Widget) -> Placed {
    Placed {
        x: widget.window.x,
        y: widget.window.y,
        size: widget.size,
    }
}

/// Opens the window of one widget, unless it is already open. Its size comes from its
/// size in cells and the grid cell; it is resized by its edges in edit mode (`resize`).
pub fn open_widget<R: Runtime>(
    app: &AppHandle<R>,
    widget: &Widget,
    cell: Cell,
) -> tauri::Result<WebviewWindow<R>> {
    let label = widget_label(&widget.id);
    if let Some(window) = app.get_webview_window(&label) {
        return Ok(window);
    }
    let (width, height) = cell.size_of(widget.size);
    let frame =
        crate::placement::window_of(Rect::new(widget.window.x, widget.window.y, width, height));
    WebviewWindowBuilder::new(
        app,
        &label,
        WebviewUrl::App(format!("widget.html?id={}", widget.id).into()),
    )
    .title(plain_title(&widget.name))
    .decorations(false)
    .transparent(true)
    .shadow(false)
    .skip_taskbar(true)
    .always_on_bottom(true)
    .minimizable(false)
    .maximizable(false)
    .resizable(false)
    .focused(false)
    .position(frame.x, frame.y)
    .inner_size(frame.width, frame.height)
    .build()
}

/// Opens a widget window, with the native glass if enabled.
fn open_widget_styled(
    app: &AppHandle,
    widget: &Widget,
    cell: Cell,
    settings: &Settings,
) -> tauri::Result<WebviewWindow> {
    let window = open_widget(app, widget, cell)?;
    crate::vibrancy::apply(&window, settings.wants_acrylic());
    crate::memory::apply(&window, crate::memory::Target::Low);
    Ok(window)
}

/// Puts every widget on the grid (snapped, on a screen, without overlap). Returns the
/// widgets with their final positions, and whether any position changed.
fn arranged(widgets: &[Widget], screens: &Screens, cell: Cell) -> (Vec<Widget>, bool) {
    let positions = layout::arrange(
        &widgets.iter().map(placed).collect::<Vec<_>>(),
        screens,
        cell,
    );
    let mut changed = false;
    let widgets = widgets
        .iter()
        .zip(positions)
        .map(|(w, (x, y))| {
            let mut w = w.clone();
            if (w.window.x - x).abs() > 0.5 || (w.window.y - y).abs() > 0.5 {
                w.window.x = x;
                w.window.y = y;
                changed = true;
            }
            w
        })
        .collect();
    (widgets, changed)
}

/// Opens every widget of the config, arranged on the grid.
pub fn restore_widgets(app: &AppHandle) -> AppResult<()> {
    let store = app.state::<ConfigStore>();
    let config = store.get();
    let cell = refresh_cell(app, &config.settings);
    let (widgets, changed) = arranged(&config.widgets, &screen_set(app), cell);
    for widget in &widgets {
        open_widget_styled(app, widget, cell, &config.settings).map_err(window_error)?;
    }
    app.state::<crate::vibrancy::VibrancyState>()
        .changed(config.settings.wants_acrylic());
    if changed {
        let saved = store.update(|c| {
            for w in &mut c.widgets {
                if let Some(a) = widgets.iter().find(|a| a.id == w.id) {
                    w.window.x = a.window.x;
                    w.window.y = a.window.y;
                }
            }
        })?;
        on_config_changed(app, &saved);
    }
    crate::icons::clear_under(app, &store.get());
    Ok(())
}

/// Resizes and moves the open widget windows to match the config and the grid cell
/// (after a size, grid or position change).
pub fn apply_layout(app: &AppHandle, config: &Config) {
    let cell = refresh_cell(app, &config.settings);
    let vibrancy = config.settings.wants_acrylic();
    if app
        .state::<crate::vibrancy::VibrancyState>()
        .changed(vibrancy)
    {
        for window in widget_windows(app) {
            crate::vibrancy::apply(&window, vibrancy);
        }
    }
    let screens = screen_set(app);
    let expanded = app.state::<crate::expand::Expanded>();
    let dragging = app.state::<crate::drag::DragState>();
    for widget in &config.widgets {
        let Some(window) = app.get_webview_window(&widget_label(&widget.id)) else {
            continue;
        };
        if dragging.is_dragging(&widget.id) {
            continue; // the drag owns its window until the drop
        }
        // An expanded widget keeps its expanded frame (e.g. a task checked while hovered).
        let frame = crate::placement::window_of(crate::expand::frame_for(
            widget,
            cell,
            &screens,
            expanded.get(&widget.id),
        ));
        if let Err(e) = window.set_size(LogicalSize::new(frame.width, frame.height)) {
            eprintln!("could not resize {}: {e}", window.label());
        }
        let current = window
            .outer_position()
            .ok()
            .zip(window.scale_factor().ok())
            .map(|(p, s)| p.to_logical::<f64>(s));
        let target = LogicalPosition::new(frame.x, frame.y);
        let moved =
            current.is_none_or(|p| (p.x - target.x).abs() > 0.5 || (p.y - target.y).abs() > 0.5);
        if moved && let Err(e) = window.set_position(target) {
            eprintln!("could not move {}: {e}", window.label());
        }
    }
}

/// Adds the widget built by `make` where the desktop is free, saves it and opens it.
fn add_widget(app: &AppHandle, make: impl FnOnce(&Config) -> Option<Widget>) -> AppResult<Config> {
    let store = app.state::<ConfigStore>();
    let screens = screen_set(app);
    let cell = current_cell(app);
    let icons = crate::icons::desktop_icons(app);
    let mut missing = false;
    let saved = store.update(|config| {
        let Some(mut widget) = make(config) else {
            missing = true;
            return;
        };
        let existing: Vec<Placed> = config.widgets.iter().map(placed).collect();
        let (x, y) = layout::slot_for_new(widget.size, &existing, &screens, cell, &icons);
        widget.window.x = x;
        widget.window.y = y;
        config.widgets.push(widget);
    })?;
    if missing {
        return Err(ErrorCode::WidgetNotFound.into());
    }
    on_config_changed(app, &saved);
    let widget = saved.widgets.last().expect("a widget was just added");
    open_widget_styled(app, widget, cell, &saved.settings).map_err(window_error)?;
    crate::icons::clear_under(app, &saved);
    Ok(saved)
}

/// Creates a widget (default 4 × 2 size) on the first free slot, opens it and opens its
/// editor, as on iOS. Its size is then changed by resizing it.
pub fn create_widget(app: &AppHandle) -> AppResult<Config> {
    let saved = add_widget(app, |config| {
        let name = t("Nouveau projet", config.settings.language);
        Some(Widget::new(
            name,
            &config.settings.widget_defaults,
            0.0,
            0.0,
        ))
    })?;
    if let Some(id) = saved.widgets.last().map(|w| w.id.clone()) {
        open_widget_config(app, &id, None)?;
    }
    Ok(saved)
}

/// Copies a widget (content and settings, fresh ids) onto the first free slot.
pub fn duplicate_widget(app: &AppHandle, id: &str) -> AppResult<Config> {
    add_widget(app, |config| {
        let lang = config.settings.language;
        config.widgets.iter().find(|w| w.id == id).map(|original| {
            original.duplicate(t_with("{name} (copie)", lang, &[("name", &original.name)]))
        })
    })
    .map_err(|e| match e.code {
        ErrorCode::WidgetNotFound => AppError::with_detail(ErrorCode::WidgetNotFound, id),
        _ => e,
    })
}

/// Removes a widget from the config and closes its window.
pub fn delete_widget(app: &AppHandle, id: &str) -> AppResult<Config> {
    let store = app.state::<ConfigStore>();
    let mut found = false;
    let saved = store.update(|config| {
        let before = config.widgets.len();
        config.widgets.retain(|w| w.id != id);
        found = config.widgets.len() != before;
    })?;
    if !found {
        return Err(AppError::with_detail(ErrorCode::WidgetNotFound, id));
    }
    crate::edit_mode::set_widget_editing(app, id, false);
    if let Some(window) = app.get_webview_window(&widget_label(id)) {
        window.destroy().map_err(window_error)?;
    }
    on_config_changed(app, &saved);
    Ok(saved)
}

/// Every open widget window.
pub fn widget_windows<R: Runtime>(app: &AppHandle<R>) -> Vec<WebviewWindow<R>> {
    app.webview_windows()
        .into_iter()
        .filter(|(label, _)| widget_id(label).is_some())
        .map(|(_, window)| window)
        .collect()
}

/// Hides every widget if at least one is visible, else shows them all.
pub fn toggle_widgets_visibility<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let windows = widget_windows(app);
    let any_visible = windows.iter().any(|w| w.is_visible().unwrap_or(false));
    for window in windows {
        if any_visible {
            window.hide()?;
        } else {
            window.show()?;
        }
    }
    Ok(())
}

fn window_error(e: tauri::Error) -> AppError {
    AppError::with_detail(ErrorCode::WindowCreate, e.to_string())
}

/// Win+D minimizes every window: widgets are shown again at once. Moves are not saved
/// here: only a drag (`drag.rs`) or a layout change moves a widget, and they save it.
///
/// A click activates a widget, and an `always_on_bottom` window is then sent below every
/// other one, its neighbours included: a widget unfolded over a neighbour would fall
/// behind it, and the next click would reach the neighbour. The clicked widget is put
/// back in front of the other widgets.
pub fn on_window_event(window: &Window, event: &WindowEvent) {
    if widget_id(window.label()).is_none() {
        return;
    }
    match event {
        WindowEvent::Focused(true) => {
            if let Some(webview) = window.app_handle().get_webview_window(window.label()) {
                crate::motion::bring_forward(&webview);
            }
        }
        WindowEvent::Moved(_) | WindowEvent::Resized(_)
            if window.is_minimized().unwrap_or(false) =>
        {
            crate::stay_visible::restore_soon(window);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_titles_drop_the_markdown_marks() {
        assert_eq!(plain_title("**Deck** *v2* ~~x~~ `y`"), "Deck v2 x y");
    }

    #[test]
    fn an_editor_request_is_read_once() {
        let requests = EditorRequests::default();
        requests.put("a", Some("todos".into()));
        assert_eq!(
            requests.take("a"),
            Some(EditorRequest {
                tab: Some("todos".into())
            })
        );
        assert_eq!(requests.take("a"), None);
    }

    #[test]
    fn widget_labels_round_trip() {
        assert_eq!(widget_label("abc"), "widget-abc");
        assert_eq!(widget_id("widget-abc"), Some("abc"));
        assert_eq!(widget_id("settings"), None);
    }
}
