//! Shape of `config.json` (version [`CURRENT_VERSION`]).
//!
//! Every struct has `#[serde(default)]`, so a file missing a field still loads with the
//! default value. Changing the persisted shape needs a migration (see `migrate.rs`).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::grid::{Cell, DEFAULT_CELL, GridSize};
use crate::i18n::Language;

pub const CURRENT_VERSION: u32 = 9;

/// Lower bound for the Linear refresh interval, to respect the API rate limits.
pub const MIN_LINEAR_REFRESH_MINUTES: u32 = 2;
pub const MIN_OPACITY: f64 = 0.02;
/// Background opacity of a widget at rest: light, the desktop shows through. Under the
/// pointer it darkens (`--widget-active-opacity` in the front).
pub const DEFAULT_OPACITY: f64 = 0.08;
/// Bounds of a manually set grid cell, in logical pixels.
pub const MIN_CELL: f64 = 32.0;
pub const MAX_CELL: f64 = 256.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Config {
    pub version: u32,
    pub settings: Settings,
    pub widgets: Vec<Widget>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: CURRENT_VERSION,
            settings: Settings::default(),
            widgets: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Theme {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Settings {
    pub theme: Theme,
    pub language: Language,
    pub linear_refresh_minutes: u32,
    /// Size, opacity and accent given to a new widget.
    pub widget_defaults: WidgetDefaults,
    /// Size of one grid cell (one desktop icon).
    pub grid: GridSettings,
    /// Accent colours offered in the colour pickers.
    pub palette: Vec<String>,
    /// Program launched by `claudeTerminal` actions that do not set their own command.
    pub claude_command: String,
    /// Extra link icon rules (domain → icon), checked before the built-in table.
    pub link_icons: Vec<LinkIconRule>,
    /// Native glass (acrylic) behind widgets on Windows 11.
    pub vibrancy: bool,
    /// Which glass the widgets show when `vibrancy` is on.
    pub glass: GlassMode,
    /// Put before the title of a ticket created from a task, to tell where it comes from.
    pub ticket_prefix: String,
}

/// What a new widget's tickets start with: `[Deskboard] <task title>`.
pub const DEFAULT_TICKET_PREFIX: &str = "[Deskboard]";

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct LinkIconRule {
    pub domain: String,
    /// A brand icon name (`github`, `notion`…) or `link`.
    pub icon: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::Dark,
            language: Language::Fr,
            linear_refresh_minutes: 10,
            widget_defaults: WidgetDefaults::default(),
            grid: GridSettings::default(),
            palette: [
                "#4ea7fc", "#4cb782", "#f2c94c", "#f2994a", "#eb5757", "#26b5ce", "#bb87fc",
                "#95a2b3",
            ]
            .map(String::from)
            .to_vec(),
            claude_command: "claude".into(),
            link_icons: Vec::new(),
            vibrancy: true,
            glass: GlassMode::default(),
            ticket_prefix: DEFAULT_TICKET_PREFIX.into(),
        }
    }
}

/// The glass behind widgets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum GlassMode {
    /// Windows' acrylic: what is really behind the widget, blurred, live (an animated
    /// wallpaper such as Wallpaper Engine included). Like a terminal with acrylic on.
    #[default]
    Blur,
    /// No blur: what is behind shows through, sharp (a terminal's plain opacity).
    Clear,
    /// The Windows wallpaper image, drawn and refracted like a lens at the edges. Shows
    /// the wallpaper file only, not an animated wallpaper.
    Wallpaper,
}

impl Settings {
    /// Whether widget windows get the native acrylic.
    pub fn wants_acrylic(&self) -> bool {
        self.vibrancy && self.glass == GlassMode::Blur
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct WidgetDefaults {
    pub size: GridSize,
    pub opacity: f64,
    pub accent: String,
}

impl Default for WidgetDefaults {
    fn default() -> Self {
        Self {
            size: GridSize::default(),
            opacity: DEFAULT_OPACITY,
            accent: "#4ea7fc".into(),
        }
    }
}

/// The grid cell is read from the desktop icons (`auto`) or set by hand.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct GridSettings {
    pub auto: bool,
    /// Used when `auto` is off, or when the desktop grid cannot be read.
    pub cell_width: f64,
    pub cell_height: f64,
}

impl Default for GridSettings {
    fn default() -> Self {
        Self {
            auto: true,
            cell_width: DEFAULT_CELL.width,
            cell_height: DEFAULT_CELL.height,
        }
    }
}

impl GridSettings {
    pub fn manual_cell(&self) -> Cell {
        Cell::new(self.cell_width, self.cell_height)
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Widget {
    pub id: String,
    pub name: String,
    pub accent: String,
    /// Papicons name shown in the title bar, in the accent colour. Empty: a coloured dot.
    pub icon: String,
    pub size: GridSize,
    pub window: WindowRect,
    pub collapsed: Collapsed,
    pub links: Vec<Link>,
    pub progress: Progress,
    pub actions: Vec<Action>,
    /// The todo markdown of v6 and before, kept as written: since v7 tasks live in tasks
    /// modules (one per category) and this text is no longer shown.
    pub todos: String,
    /// Content blocks under the title bar, in display order: each takes the first free
    /// place of the module grid that fits it.
    #[serde(default = "default_modules")]
    pub modules: Vec<Module>,
}

/// A module placed in the widget's module grid: `w` icon cells wide, `h` half cells high.
/// Its limits depend on its kind and are kept by the front (`lib/widgets/modules.ts`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct Module {
    pub id: String,
    pub kind: ModuleKind,
    pub w: u32,
    pub h: u32,
    /// Tasks modules: the category's name (empty: « Tâches »), Papicons icon and colour
    /// (empty: the widget's), and its tasks in order.
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub color: String,
    #[serde(default)]
    pub tasks: Vec<Task>,
    /// Tasks modules: where a new task also becomes a ticket (none by default).
    #[serde(default)]
    pub tickets: TicketTarget,
}

/// The service a tasks module sends its new tasks to, as tickets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum TicketService {
    #[default]
    None,
    Linear,
    Github,
}

/// Where the tickets of a tasks module go: a Linear project, or a GitHub repository.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct TicketTarget {
    pub service: TicketService,
    /// Linear: the project the issue is created in (with its first team).
    pub linear_project_id: String,
    /// GitHub: `owner/name` of the repository.
    pub github_repo: String,
}

/// The ticket created from a task: its short key (`ENG-12`, `owner/repo#4`) and address.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct TicketLink {
    pub key: String,
    pub url: String,
}

/// A task card, as on Trello: a title, a markdown description (links, images) and done.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: String,
    pub done: bool,
    /// When it was checked (ms since the epoch): the latest one is shown on top.
    #[ts(type = "number | null")]
    pub done_at: Option<u64>,
    /// The ticket created from this task, if any.
    pub ticket: Option<TicketLink>,
}

impl Module {
    /// Two cells wide and one cell (two half cells) high; the overall progress is a
    /// strip as wide as a default widget and half a cell high.
    pub fn new(kind: ModuleKind) -> Self {
        let (w, h) = match kind {
            ModuleKind::Overall => (GridSize::default().cols, 1),
            _ => (2, 2),
        };
        Self {
            id: new_id(),
            kind,
            w,
            h,
            title: String::new(),
            icon: String::new(),
            color: String::new(),
            tasks: Vec::new(),
            tickets: TicketTarget::default(),
        }
    }
}

/// Largest module: as wide as the widest widget, twice as high (half cells).
pub const MAX_MODULE_W: u32 = GridSize::MAX.cols;
pub const MAX_MODULE_H: u32 = GridSize::MAX.rows * 2;

/// A content block of the widget body, added, removed and reordered in edit mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ModuleKind {
    /// The project's overall progress: one bar and a percentage, green near the end.
    Overall,
    Actions,
    Todos,
    /// One progress line per milestone (Linear) or segment (manual).
    Milestones,
}

impl ModuleKind {
    pub const ALL: [Self; 4] = [Self::Overall, Self::Actions, Self::Todos, Self::Milestones];
}

/// What a widget shows when its file predates modules, and what a new widget gets.
pub fn default_modules() -> Vec<Module> {
    ModuleKind::ALL.into_iter().map(Module::new).collect()
}

/// Top-left position in logical pixels (so it survives DPI changes) and background
/// opacity. The size comes from the widget's size in cells and the grid cell.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct WindowRect {
    pub x: f64,
    pub y: f64,
    pub opacity: f64,
}

impl Default for WindowRect {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            opacity: WidgetDefaults::default().opacity,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Collapsed {
    pub links: bool,
    pub progress: bool,
    pub actions: bool,
    pub todos: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Link {
    pub id: String,
    pub url: String,
    pub label: Option<String>,
    pub icon_override: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ProgressSource {
    #[default]
    None,
    Linear,
    Manual,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ProgressDisplay {
    #[default]
    Global,
    Milestones,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum SegmentWidth {
    #[default]
    ByIssueCount,
    Equal,
}

/// Progress bar settings. Fetched Linear data lives in `cache.json`, not here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Progress {
    pub source: ProgressSource,
    pub display: ProgressDisplay,
    pub linear_project_id: Option<String>,
    pub include_no_milestone: bool,
    pub segment_width: SegmentWidth,
    /// Colour per Linear milestone id.
    pub milestone_colors: BTreeMap<String, String>,
    pub manual_segments: Vec<ManualSegment>,
}

impl Default for Progress {
    fn default() -> Self {
        Self {
            source: ProgressSource::None,
            display: ProgressDisplay::Global,
            linear_project_id: None,
            include_no_milestone: true,
            segment_width: SegmentWidth::ByIssueCount,
            milestone_colors: BTreeMap::new(),
            manual_segments: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct ManualSegment {
    pub id: String,
    pub name: String,
    pub done: u32,
    pub total: u32,
    pub color: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum ActionType {
    #[default]
    OpenFolder,
    ClaudeTerminal,
    OpenUrl,
    Command,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(export)]
pub struct Action {
    pub id: String,
    pub label: String,
    /// lucide icon name.
    pub icon: String,
    #[serde(rename = "type")]
    pub kind: ActionType,
    pub path: Option<String>,
    pub url: Option<String>,
    /// Program to run; for `claudeTerminal`, `None` means `settings.claudeCommand`.
    pub command: Option<String>,
    pub args: Vec<String>,
}

pub fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn ensure_id(id: &mut String) {
    if id.trim().is_empty() {
        *id = new_id();
    }
}

impl Widget {
    /// A widget with the configured defaults, placed at `(x, y)`.
    pub fn new(name: impl Into<String>, defaults: &WidgetDefaults, x: f64, y: f64) -> Self {
        Self {
            id: new_id(),
            name: name.into(),
            accent: defaults.accent.clone(),
            size: defaults.size,
            window: WindowRect {
                x,
                y,
                opacity: defaults.opacity,
            },
            modules: default_modules(),
            ..Self::default()
        }
    }
}

impl Widget {
    /// A copy with fresh ids everywhere and a new name. The caller places it on the grid.
    pub fn duplicate(&self, name: String) -> Self {
        let mut copy = self.clone();
        copy.id = new_id();
        copy.name = name;
        copy.links.iter_mut().for_each(|l| l.id = new_id());
        copy.actions.iter_mut().for_each(|a| a.id = new_id());
        for module in &mut copy.modules {
            module.id = new_id();
            module.tasks.iter_mut().for_each(|t| t.id = new_id());
        }
        copy.progress
            .manual_segments
            .iter_mut()
            .for_each(|m| m.id = new_id());
        copy
    }
}

impl Config {
    /// Repairs values a hand-edited or older file may get wrong: missing ids, duplicate
    /// widget ids, out-of-range opacity, size or refresh interval.
    pub fn normalize(&mut self) {
        let s = &mut self.settings;
        s.linear_refresh_minutes = s.linear_refresh_minutes.max(MIN_LINEAR_REFRESH_MINUTES);
        s.widget_defaults.opacity = clamp_opacity(s.widget_defaults.opacity);
        s.widget_defaults.size = s.widget_defaults.size.clamped();
        let d = GridSettings::default();
        s.grid.cell_width = finite_or(s.grid.cell_width, d.cell_width).clamp(MIN_CELL, MAX_CELL);
        s.grid.cell_height = finite_or(s.grid.cell_height, d.cell_height).clamp(MIN_CELL, MAX_CELL);

        let mut seen = std::collections::HashSet::new();
        for widget in &mut self.widgets {
            ensure_id(&mut widget.id);
            if !seen.insert(widget.id.clone()) {
                widget.id = new_id();
                seen.insert(widget.id.clone());
            }
            widget.size = widget.size.clamped();
            let w = &mut widget.window;
            w.opacity = clamp_opacity(w.opacity);
            w.x = finite_or(w.x, 0.0);
            w.y = finite_or(w.y, 0.0);
            let mut ids = std::collections::HashSet::new();
            for module in &mut widget.modules {
                ensure_id(&mut module.id);
                if !ids.insert(module.id.clone()) {
                    module.id = new_id();
                    ids.insert(module.id.clone());
                }
                module.w = module.w.clamp(1, MAX_MODULE_W);
                module.h = module.h.clamp(1, MAX_MODULE_H);
                module.tasks.iter_mut().for_each(|t| ensure_id(&mut t.id));
            }
            widget.links.iter_mut().for_each(|l| ensure_id(&mut l.id));
            widget.actions.iter_mut().for_each(|a| ensure_id(&mut a.id));
            widget
                .progress
                .manual_segments
                .iter_mut()
                .for_each(|m| ensure_id(&mut m.id));
        }
    }
}

fn finite_or(value: f64, fallback: f64) -> f64 {
    if value.is_finite() { value } else { fallback }
}

fn clamp_opacity(value: f64) -> f64 {
    finite_or(value, 1.0).clamp(MIN_OPACITY, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_spec_example_loads_after_migration() {
        let v1 = serde_json::from_str(include_str!("../../tests/fixtures/config_v1.json")).unwrap();
        let migrated = super::super::migrate::migrate(v1).unwrap().value;
        let config: Config = serde_json::from_value(migrated).unwrap();
        assert_eq!(config.version, CURRENT_VERSION);
        let widget = &config.widgets[0];
        // 380 × 560 px is closest to 4 × 4 cells of 96 × 84.
        assert_eq!(widget.size, GridSize::new(4, 4));
        assert_eq!(widget.name, "Mon projet");
        assert_eq!(widget.actions[0].kind, ActionType::OpenFolder);
        assert_eq!(widget.progress.source, ProgressSource::Manual);
        assert_eq!(widget.progress.manual_segments[0].total, 10);
    }

    #[test]
    fn missing_fields_take_their_defaults() {
        let config: Config = serde_json::from_str(r#"{ "version": 1, "widgets": [{}] }"#).unwrap();
        assert_eq!(config.settings, Settings::default());
        assert_eq!(config.widgets[0].window, WindowRect::default());
        assert!(config.widgets[0].progress.include_no_milestone);
    }

    #[test]
    fn action_type_is_serialized_as_type() {
        let value = serde_json::to_value(Action::default()).unwrap();
        assert_eq!(value["type"], "openFolder");
        assert!(value.get("kind").is_none());
    }

    #[test]
    fn a_widget_without_modules_gets_the_default_ones() {
        let widget: Widget = serde_json::from_str(r#"{ "id": "a", "name": "A" }"#).unwrap();
        let kinds: Vec<ModuleKind> = widget.modules.iter().map(|m| m.kind).collect();
        assert_eq!(kinds, ModuleKind::ALL.to_vec());
        let empty: Widget = serde_json::from_str(r#"{ "id": "a", "modules": [] }"#).unwrap();
        assert!(empty.modules.is_empty(), "removing every module is kept");
    }

    #[test]
    fn normalize_repairs_module_ids_and_sizes() {
        let mut config = Config::default();
        let mut widget = Widget::new("A", &WidgetDefaults::default(), 0.0, 0.0);
        let module = |id: &str, w, h| Module {
            id: id.into(),
            w,
            h,
            ..Module::new(ModuleKind::Todos)
        };
        widget.modules = vec![module("a", 0, 99), module("a", 3, 1), module("", 2, 2)];
        config.widgets.push(widget);
        config.normalize();
        let modules = &config.widgets[0].modules;
        assert_eq!((modules[0].w, modules[0].h), (1, MAX_MODULE_H));
        assert_ne!(modules[1].id, "a", "a duplicate id is replaced");
        assert!(!modules[2].id.is_empty());
        // Several modules of one kind are allowed (one tasks module per category).
        assert_eq!(modules.len(), 3);
    }

    #[test]
    fn duplicate_gives_fresh_ids() {
        let mut original = Widget::new("A", &WidgetDefaults::default(), 10.0, 20.0);
        original.links.push(Link {
            id: "l1".into(),
            url: "https://example.com".into(),
            ..Link::default()
        });
        original.todos = "- [ ] x".into();
        let copy = original.duplicate("A (copie)".into());
        assert_ne!(copy.id, original.id);
        assert_ne!(copy.links[0].id, original.links[0].id);
        assert_eq!(copy.links[0].url, original.links[0].url);
        assert_eq!(copy.name, "A (copie)");
        assert_eq!(copy.size, original.size);
        assert_eq!(copy.todos, original.todos);
    }

    #[test]
    fn normalize_repairs_ids_and_ranges() {
        let mut config = Config::default();
        let mut a = Widget::new("A", &WidgetDefaults::default(), 0.0, 0.0);
        a.window.opacity = 5.0;
        a.window.x = f64::NAN;
        a.links.push(Link::default());
        let mut b = a.clone();
        b.window.opacity = 0.0;
        config.widgets = vec![a, b];
        config.settings.linear_refresh_minutes = 0;
        config.settings.grid.cell_width = 1.0;
        config.settings.grid.cell_height = f64::INFINITY;

        config.normalize();

        assert_eq!(config.settings.grid.cell_width, MIN_CELL);
        assert_eq!(config.settings.grid.cell_height, DEFAULT_CELL.height);

        let [a, b] = &config.widgets[..] else {
            panic!()
        };
        assert_ne!(a.id, b.id);
        assert!(!a.links[0].id.is_empty());
        assert_eq!(a.window.opacity, 1.0);
        assert_eq!(b.window.opacity, MIN_OPACITY);
        assert_eq!(a.window.x, 0.0);
        assert_eq!(
            config.settings.linear_refresh_minutes,
            MIN_LINEAR_REFRESH_MINUTES
        );
    }
}
