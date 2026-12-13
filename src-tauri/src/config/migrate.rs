//! Config format migrations, applied to raw JSON before typed deserialization.
//!
//! To change the persisted shape: bump `CURRENT_VERSION`, append `migrate_vN_to_vN+1` to
//! [`MIGRATIONS`], add `tests/fixtures/config_vN.json` and a test that migrates it.

use serde_json::{Value, json};

use super::schema::CURRENT_VERSION;
use crate::grid::{DEFAULT_CELL, GridSize};

pub type Migration = fn(Value) -> Value;

/// `MIGRATIONS[i]` turns version `i + 1` into version `i + 2`.
pub const MIGRATIONS: &[Migration] = &[
    migrate_v1_to_v2,
    migrate_v2_to_v3,
    migrate_v3_to_v4,
    migrate_v4_to_v5,
    migrate_v5_to_v6,
    migrate_v6_to_v7,
    migrate_v7_to_v8,
    migrate_v8_to_v9,
];

/// The size families of v2, as `(name, cols, rows)`.
const V2_FAMILIES: [(&str, u32, u32); 4] = [
    ("small", 2, 2),
    ("medium", 4, 2),
    ("large", 4, 4),
    ("extraLarge", 8, 4),
];
const V2_DEFAULT_FAMILY: &str = "medium";

/// The v2 family whose cell count is closest to `width × height` pixels.
fn closest_v2_family(width: f64, height: f64) -> &'static str {
    let (cw, ch) = (width / DEFAULT_CELL.width, height / DEFAULT_CELL.height);
    V2_FAMILIES
        .iter()
        .min_by(|a, b| {
            let d = |(_, w, h): &(&str, u32, u32)| {
                (f64::from(*w) - cw).abs() + (f64::from(*h) - ch).abs()
            };
            d(a).total_cmp(&d(b))
        })
        .map_or(V2_DEFAULT_FAMILY, |(name, _, _)| name)
}

/// v2 (WidgetKit model): a widget has a size family instead of a free width and height.
/// The family is the one closest to the old size, measured in default grid cells.
pub fn migrate_v1_to_v2(mut value: Value) -> Value {
    if let Some(widgets) = value.get_mut("widgets").and_then(Value::as_array_mut) {
        for widget in widgets {
            let Some(window) = widget.get_mut("window").and_then(Value::as_object_mut) else {
                continue;
            };
            let width = window.remove("width").and_then(|v| v.as_f64());
            let height = window.remove("height").and_then(|v| v.as_f64());
            let family = match (width, height) {
                (Some(w), Some(h)) => closest_v2_family(w, h),
                _ => V2_DEFAULT_FAMILY,
            };
            widget["size"] = json!(family);
        }
    }
    if let Some(defaults) = value
        .get_mut("settings")
        .and_then(|s| s.get_mut("widgetDefaults"))
        .and_then(Value::as_object_mut)
    {
        defaults.remove("width");
        defaults.remove("height");
        defaults.insert("size".into(), json!(V2_DEFAULT_FAMILY));
    }
    value
}

/// v3: a widget is resized by its edges to any whole number of cells. Its size family
/// becomes the same size in cells (an unknown family becomes the default 4 × 2).
pub fn migrate_v2_to_v3(mut value: Value) -> Value {
    fn cells(family: &Value) -> Value {
        let size = V2_FAMILIES
            .iter()
            .find(|(name, _, _)| family.as_str() == Some(name))
            .map_or(GridSize::default(), |(_, cols, rows)| {
                GridSize::new(*cols, *rows)
            });
        json!(size)
    }
    if let Some(widgets) = value.get_mut("widgets").and_then(Value::as_array_mut) {
        for widget in widgets.iter_mut().filter_map(Value::as_object_mut) {
            if let Some(family) = widget.get("size") {
                let size = cells(family);
                widget.insert("size".into(), size);
            }
        }
    }
    if let Some(defaults) = value
        .get_mut("settings")
        .and_then(|s| s.get_mut("widgetDefaults"))
        .and_then(Value::as_object_mut)
    {
        // Every new widget starts at 4 × 2: the size is changed by resizing it.
        defaults.insert("size".into(), json!(GridSize::default()));
    }
    value
}

/// Default background opacity up to v3.
const V3_DEFAULT_OPACITY: f64 = 0.92;
/// Default background opacity from v4 to v7.
const V4_DEFAULT_OPACITY: f64 = 0.2;

/// Sets `holder.opacity` to `to` when it is still `from` (a default nobody changed).
fn replace_default_opacity(holder: Option<&mut Value>, from: f64, to: f64) {
    let Some(opacity) = holder.and_then(|h| h.get_mut("opacity")) else {
        return;
    };
    if opacity.as_f64().is_some_and(|o| (o - from).abs() < 1e-6) {
        *opacity = json!(to);
    }
}

/// v4: a widget is light at rest and dark under the pointer, so the default background
/// opacity drops to 20 %. Opacities still at the old default follow; chosen ones stay.
pub fn migrate_v3_to_v4(mut value: Value) -> Value {
    let lighten = |holder: Option<&mut Value>| {
        replace_default_opacity(holder, V3_DEFAULT_OPACITY, V4_DEFAULT_OPACITY)
    };
    if let Some(widgets) = value.get_mut("widgets").and_then(Value::as_array_mut) {
        for widget in widgets {
            lighten(widget.get_mut("window"));
        }
    }
    lighten(
        value
            .get_mut("settings")
            .and_then(|s| s.get_mut("widgetDefaults")),
    );
    value
}

/// v5: modules are placed on a grid and resized, so each one gets an id and a size: as
/// wide as the columns of v4 (one module per two cells of width, three at most) and one
/// cell high (two half cells). A widget without a `modules` list keeps getting the
/// defaults.
pub fn migrate_v4_to_v5(mut value: Value) -> Value {
    let Some(widgets) = value.get_mut("widgets").and_then(Value::as_array_mut) else {
        return value;
    };
    for widget in widgets {
        let cols = widget
            .get("size")
            .and_then(|s| s.get("cols"))
            .and_then(Value::as_u64)
            .unwrap_or(u64::from(GridSize::default().cols))
            .max(1);
        let columns = (cols / 2).clamp(1, 3);
        let w = (cols / columns).max(1);
        let Some(modules) = widget.get_mut("modules").and_then(Value::as_array_mut) else {
            continue;
        };
        *modules = modules
            .iter()
            .filter_map(Value::as_str)
            .map(|kind| json!({ "id": super::schema::new_id(), "kind": kind, "w": w, "h": 2 }))
            .collect();
    }
    value
}

/// v6: the overall progress bar under the title becomes a module. A widget that tracks a
/// progress (manual or Linear) gets it first, as wide as the widget and half a cell high.
pub fn migrate_v5_to_v6(mut value: Value) -> Value {
    let Some(widgets) = value.get_mut("widgets").and_then(Value::as_array_mut) else {
        return value;
    };
    for widget in widgets {
        let tracked = widget
            .get("progress")
            .and_then(|p| p.get("source"))
            .and_then(Value::as_str)
            .is_some_and(|source| source != "none");
        let cols = widget
            .get("size")
            .and_then(|s| s.get("cols"))
            .and_then(Value::as_u64)
            .unwrap_or(u64::from(GridSize::default().cols));
        let Some(modules) = widget.get_mut("modules").and_then(Value::as_array_mut) else {
            continue;
        };
        let has_overall = modules.iter().any(|m| m["kind"] == "overall");
        if tracked && !has_overall {
            modules.insert(
                0,
                json!({ "id": super::schema::new_id(), "kind": "overall", "w": cols.max(2), "h": 1 }),
            );
        }
    }
    value
}

/// v7: tasks are cards in tasks modules, one module per category. Each list of the todo
/// markdown becomes the tasks of a module: the first list fills the widget's tasks module,
/// the next ones get a module each, right after it. The markdown itself is kept as is in
/// `todos` (nothing is lost), no longer shown.
pub fn migrate_v6_to_v7(mut value: Value) -> Value {
    use super::legacy_todos::{self, papicon_for};
    use super::schema::new_id;
    let Some(widgets) = value.get_mut("widgets").and_then(Value::as_array_mut) else {
        return value;
    };
    for widget in widgets {
        let text = widget
            .get("todos")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let lists = legacy_todos::parse(&text);
        let Some(modules) = widget.get_mut("modules").and_then(Value::as_array_mut) else {
            continue;
        };
        let module_of = |list: &legacy_todos::LegacyList, base: &Value| {
            let mut module = base.clone();
            let tasks: Vec<Value> = list
                .tasks
                .iter()
                .map(|t| {
                    json!({
                        "id": new_id(),
                        "title": t.title,
                        "description": t.description,
                        "done": t.done,
                        "doneAt": null,
                    })
                })
                .collect();
            module["title"] = json!(list.name);
            module["icon"] = json!(if list.icon.is_empty() {
                String::new()
            } else {
                papicon_for(&list.icon).to_owned()
            });
            module["color"] = json!(list.color);
            module["tasks"] = json!(tasks);
            module
        };
        let Some(index) = modules.iter().position(|m| m["kind"] == "todos") else {
            continue;
        };
        let base = modules[index].clone();
        let mut filled: Vec<Value> = lists.iter().map(|l| module_of(l, &base)).collect();
        if filled.is_empty() {
            continue;
        }
        for extra in filled.iter_mut().skip(1) {
            extra["id"] = json!(new_id());
        }
        modules.splice(index..=index, filled);
    }
    value
}

/// v8: the glass gets clearer, the default opacity at rest drops from 20 % to 8 %. Again
/// only opacities still at the old default follow.
pub fn migrate_v7_to_v8(mut value: Value) -> Value {
    let to = super::schema::DEFAULT_OPACITY;
    if let Some(widgets) = value.get_mut("widgets").and_then(Value::as_array_mut) {
        for widget in widgets {
            replace_default_opacity(widget.get_mut("window"), V4_DEFAULT_OPACITY, to);
        }
    }
    replace_default_opacity(
        value
            .get_mut("settings")
            .and_then(|s| s.get_mut("widgetDefaults")),
        V4_DEFAULT_OPACITY,
        to,
    );
    value
}

/// v9: tasks can become Linear or GitHub tickets. Existing files get the default title
/// prefix; modules send no tickets and tasks have none until the user chooses a service.
pub fn migrate_v8_to_v9(mut value: Value) -> Value {
    if let Some(settings) = value.get_mut("settings").and_then(Value::as_object_mut) {
        settings
            .entry("ticketPrefix")
            .or_insert_with(|| json!(super::schema::DEFAULT_TICKET_PREFIX));
    }
    value
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MigrateError {
    #[error("config root is not a JSON object")]
    NotAnObject,
    #[error("config version is missing or not a positive integer")]
    BadVersion,
    #[error("config version {found} is newer than this app (supports up to {supported})")]
    TooNew { found: u32, supported: u32 },
}

#[derive(Debug, PartialEq)]
pub struct Migrated {
    pub value: Value,
    /// Version read from the file, before migration.
    pub from_version: u32,
}

pub fn migrate(value: Value) -> Result<Migrated, MigrateError> {
    migrate_with(value, MIGRATIONS, CURRENT_VERSION)
}

pub fn migrate_with(
    mut value: Value,
    migrations: &[Migration],
    current: u32,
) -> Result<Migrated, MigrateError> {
    let from_version = read_version(&value)?;
    if from_version > current {
        return Err(MigrateError::TooNew {
            found: from_version,
            supported: current,
        });
    }
    for version in from_version..current {
        let step = migrations[(version - 1) as usize];
        value = step(value);
        value["version"] = Value::from(version + 1);
    }
    Ok(Migrated {
        value,
        from_version,
    })
}

fn read_version(value: &Value) -> Result<u32, MigrateError> {
    let object = value.as_object().ok_or(MigrateError::NotAnObject)?;
    object
        .get("version")
        .and_then(Value::as_u64)
        .and_then(|v| u32::try_from(v).ok())
        .filter(|v| *v >= 1)
        .ok_or(MigrateError::BadVersion)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn v1_to_v2(mut value: Value) -> Value {
        // Example: settings.theme becomes settings.appearance.theme
        let theme = value["settings"]["theme"].take();
        value["settings"]["appearance"] = json!({ "theme": theme });
        value["settings"].as_object_mut().unwrap().remove("theme");
        value
    }

    fn v2_to_v3(mut value: Value) -> Value {
        value["settings"]["appearance"]["compact"] = json!(true);
        value
    }

    const CHAIN: &[Migration] = &[v1_to_v2, v2_to_v3];

    #[test]
    fn applies_every_step_in_order_and_bumps_the_version() {
        let migrated = migrate_with(
            json!({ "version": 1, "settings": { "theme": "light" } }),
            CHAIN,
            3,
        )
        .unwrap();
        assert_eq!(migrated.from_version, 1);
        assert_eq!(
            migrated.value,
            json!({ "version": 3, "settings": { "appearance": { "theme": "light", "compact": true } } })
        );
    }

    #[test]
    fn starts_from_the_file_version() {
        let value = json!({ "version": 2, "settings": { "appearance": { "theme": "dark" } } });
        let migrated = migrate_with(value, CHAIN, 3).unwrap();
        assert_eq!(migrated.value["settings"]["appearance"]["compact"], true);
    }

    #[test]
    fn leaves_a_current_file_untouched() {
        let value = json!({ "version": 3, "x": 1 });
        assert_eq!(migrate_with(value.clone(), CHAIN, 3).unwrap().value, value);
    }

    #[test]
    fn refuses_a_file_from_a_newer_app() {
        assert_eq!(
            migrate_with(json!({ "version": 4 }), CHAIN, 3),
            Err(MigrateError::TooNew {
                found: 4,
                supported: 3
            })
        );
    }

    #[test]
    fn rejects_bad_versions_and_non_objects() {
        for value in [
            json!({}),
            json!({ "version": 0 }),
            json!({ "version": "1" }),
        ] {
            assert_eq!(migrate_with(value, CHAIN, 3), Err(MigrateError::BadVersion));
        }
        assert_eq!(
            migrate_with(json!([]), CHAIN, 3),
            Err(MigrateError::NotAnObject)
        );
    }

    #[test]
    fn v1_to_v2_turns_free_sizes_into_families() {
        let v1 = json!({
            "version": 1,
            "settings": { "widgetDefaults": { "width": 380, "height": 560, "opacity": 0.9 } },
            "widgets": [
                { "id": "a", "window": { "x": 10, "y": 20, "width": 380, "height": 170, "opacity": 0.8 } },
                { "id": "b", "window": { "x": 0, "y": 0 } },
                { "id": "c" }
            ]
        });
        let v2 = migrate_v1_to_v2(v1);
        assert_eq!(v2["widgets"][0]["size"], "medium");
        assert_eq!(
            v2["widgets"][0]["window"],
            json!({ "x": 10, "y": 20, "opacity": 0.8 })
        );
        assert_eq!(v2["widgets"][1]["size"], "medium");
        assert!(v2["widgets"][2].get("size").is_none());
        assert_eq!(
            v2["settings"]["widgetDefaults"],
            json!({ "opacity": 0.9, "size": "medium" })
        );
    }

    #[test]
    fn v1_to_v2_does_not_invent_missing_sections() {
        let v2 = migrate_v1_to_v2(json!({ "version": 1 }));
        assert_eq!(v2, json!({ "version": 1 }));
    }

    #[test]
    fn v2_to_v3_turns_families_into_cells() {
        let v2 = json!({
            "version": 2,
            "settings": { "widgetDefaults": { "size": "large", "opacity": 0.9 } },
            "widgets": [
                { "id": "a", "size": "small" },
                { "id": "b", "size": "medium" },
                { "id": "c", "size": "large" },
                { "id": "d", "size": "extraLarge" },
                { "id": "e", "size": "huge" },
                { "id": "f" }
            ]
        });
        let v3 = migrate_v2_to_v3(v2);
        let sizes: Vec<Value> = (0..5).map(|i| v3["widgets"][i]["size"].clone()).collect();
        assert_eq!(
            sizes,
            vec![
                json!({ "cols": 2, "rows": 2 }),
                json!({ "cols": 4, "rows": 2 }),
                json!({ "cols": 4, "rows": 4 }),
                json!({ "cols": 8, "rows": 4 }),
                json!({ "cols": 4, "rows": 2 }),
            ]
        );
        assert!(v3["widgets"][5].get("size").is_none());
        assert_eq!(
            v3["settings"]["widgetDefaults"],
            json!({ "size": { "cols": 4, "rows": 2 }, "opacity": 0.9 })
        );
    }

    #[test]
    fn v2_to_v3_does_not_invent_missing_sections() {
        let v3 = migrate_v2_to_v3(json!({ "version": 2 }));
        assert_eq!(v3, json!({ "version": 2 }));
    }

    #[test]
    fn the_v2_fixture_keeps_every_widget_and_its_size() {
        let value: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/config_v2.json")).unwrap();
        let migrated = migrate(value).unwrap();
        assert_eq!(migrated.from_version, 2);
        let config: super::super::schema::Config = serde_json::from_value(migrated.value).unwrap();
        let sizes: Vec<GridSize> = config.widgets.iter().map(|w| w.size).collect();
        assert_eq!(sizes, vec![GridSize::new(4, 4), GridSize::new(2, 2)]);
        assert_eq!(config.widgets[0].name, "Mon projet");
        assert_eq!(config.settings.widget_defaults.size, GridSize::default());
    }

    #[test]
    fn v3_to_v4_lightens_only_the_old_default_opacity() {
        let v3 = json!({
            "version": 3,
            "settings": { "widgetDefaults": { "opacity": 0.92 } },
            "widgets": [
                { "id": "a", "window": { "x": 0, "y": 0, "opacity": 0.92 } },
                { "id": "b", "window": { "x": 0, "y": 0, "opacity": 0.6 } },
                { "id": "c" }
            ]
        });
        let v4 = migrate_v3_to_v4(v3);
        assert_eq!(v4["widgets"][0]["window"]["opacity"], 0.2);
        assert_eq!(v4["widgets"][1]["window"]["opacity"], 0.6);
        assert!(v4["widgets"][2].get("window").is_none());
        assert_eq!(v4["settings"]["widgetDefaults"]["opacity"], 0.2);
    }

    #[test]
    fn the_v3_fixture_migrates_to_the_current_version() {
        let value: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/config_v3.json")).unwrap();
        let migrated = migrate(value).unwrap();
        assert_eq!(migrated.from_version, 3);
        let config: super::super::schema::Config = serde_json::from_value(migrated.value).unwrap();
        let opacities: Vec<f64> = config.widgets.iter().map(|w| w.window.opacity).collect();
        // 0.92 → 0.2 (v4) → 0.08 (v8); a chosen opacity stays.
        assert_eq!(opacities, vec![0.08, 0.8]);
    }

    #[test]
    fn v4_to_v5_gives_each_module_an_id_and_the_old_column_width() {
        let v4 = json!({
            "version": 4,
            "widgets": [
                { "id": "a", "size": { "cols": 4, "rows": 2 }, "modules": ["actions", "todos"] },
                { "id": "b", "size": { "cols": 8, "rows": 4 }, "modules": ["milestones"] },
                { "id": "c", "size": { "cols": 2, "rows": 2 }, "modules": [] },
                { "id": "d" }
            ]
        });
        let v5 = migrate_v4_to_v5(v4);
        let a = &v5["widgets"][0]["modules"];
        assert_eq!(a[0]["kind"], "actions");
        assert_eq!((a[0]["w"].clone(), a[0]["h"].clone()), (json!(2), json!(2)));
        assert_eq!(a[1]["kind"], "todos");
        assert_ne!(a[0]["id"], a[1]["id"]);
        // 8 cells, three columns in v4: modules two cells wide.
        assert_eq!(v5["widgets"][1]["modules"][0]["w"], 2);
        assert_eq!(v5["widgets"][2]["modules"], json!([]));
        assert!(v5["widgets"][3].get("modules").is_none());
    }

    #[test]
    fn the_v4_fixture_migrates_to_the_current_version() {
        let value: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/config_v4.json")).unwrap();
        let migrated = migrate(value).unwrap();
        assert_eq!(migrated.from_version, 4);
        let config: super::super::schema::Config = serde_json::from_value(migrated.value).unwrap();
        let first: Vec<_> = config.widgets[0]
            .modules
            .iter()
            .map(|m| (m.kind, m.w, m.h))
            .collect();
        use super::super::schema::ModuleKind::*;
        // v6 then puts the overall progress first (the widget tracks a manual progress).
        assert_eq!(
            first,
            vec![
                (Overall, 4, 1),
                (Actions, 2, 2),
                (Todos, 2, 2),
                (Milestones, 2, 2)
            ]
        );
        assert_eq!(config.widgets[1].modules.len(), 2);
    }

    #[test]
    fn v5_to_v6_adds_the_overall_module_to_tracked_widgets() {
        let v5 = json!({
            "version": 5,
            "widgets": [
                {
                    "id": "a",
                    "size": { "cols": 4, "rows": 2 },
                    "progress": { "source": "manual" },
                    "modules": [{ "id": "m", "kind": "todos", "w": 2, "h": 2 }]
                },
                { "id": "b", "progress": { "source": "none" }, "modules": [] },
                {
                    "id": "c",
                    "progress": { "source": "linear" },
                    "modules": [{ "id": "o", "kind": "overall", "w": 3, "h": 1 }]
                }
            ]
        });
        let v6 = migrate_v5_to_v6(v5);
        let a = &v6["widgets"][0]["modules"];
        assert_eq!(a[0]["kind"], "overall");
        assert_eq!((a[0]["w"].clone(), a[0]["h"].clone()), (json!(4), json!(1)));
        assert_eq!(a[1]["id"], "m");
        assert_eq!(v6["widgets"][1]["modules"], json!([]));
        assert_eq!(v6["widgets"][2]["modules"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn the_v5_fixture_migrates_to_the_current_version() {
        let value: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/config_v5.json")).unwrap();
        let migrated = migrate(value).unwrap();
        assert_eq!(migrated.from_version, 5);
        let config: super::super::schema::Config = serde_json::from_value(migrated.value).unwrap();
        use super::super::schema::ModuleKind;
        // The first widget tracks a manual progress: it gets the overall module first.
        assert_eq!(config.widgets[0].modules[0].kind, ModuleKind::Overall);
        assert_eq!(config.widgets[0].modules.len(), 4);
    }

    #[test]
    fn v6_to_v7_turns_each_list_into_a_tasks_module() {
        let v6 = json!({
            "version": 6,
            "widgets": [{
                "id": "a",
                "todos": "- [ ] a\n  details\n--- icon:rocket name:Back color:#f00\n- [x] b\n",
                "modules": [
                    { "id": "o", "kind": "overall", "w": 4, "h": 1 },
                    { "id": "t", "kind": "todos", "w": 2, "h": 2 },
                    { "id": "x", "kind": "actions", "w": 2, "h": 2 }
                ]
            }, {
                "id": "b",
                "todos": "- [ ] lonely",
                "modules": [{ "id": "z", "kind": "actions", "w": 2, "h": 2 }]
            }]
        });
        let v7 = migrate_v6_to_v7(v6);
        let modules = &v7["widgets"][0]["modules"];
        let kinds: Vec<&str> = modules
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["kind"].as_str().unwrap())
            .collect();
        assert_eq!(kinds, ["overall", "todos", "todos", "actions"]);
        assert_eq!(modules[1]["id"], "t", "the first list keeps the module");
        assert_eq!(modules[1]["tasks"][0]["title"], "a");
        assert_eq!(modules[1]["tasks"][0]["description"], "details");
        assert_eq!(modules[2]["title"], "Back");
        assert_eq!(modules[2]["icon"], "sparkles");
        assert_eq!(modules[2]["color"], "#f00");
        assert_eq!(modules[2]["tasks"][0]["done"], true);
        assert_ne!(modules[2]["id"], "t");
        // The markdown stays, and a widget without a tasks module is left alone.
        assert!(v7["widgets"][0]["todos"].as_str().unwrap().contains("Back"));
        assert_eq!(v7["widgets"][1]["modules"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn the_v6_fixture_migrates_to_the_current_version() {
        let value: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/config_v6.json")).unwrap();
        let migrated = migrate(value).unwrap();
        assert_eq!(migrated.from_version, 6);
        let config: super::super::schema::Config = serde_json::from_value(migrated.value).unwrap();
        let tasks: Vec<&str> = config.widgets[0]
            .modules
            .iter()
            .flat_map(|m| m.tasks.iter().map(|t| t.title.as_str()))
            .collect();
        assert_eq!(tasks, ["Première tâche"]);
    }

    #[test]
    fn v7_to_v8_clears_only_the_old_default_opacity() {
        let v7 = json!({
            "version": 7,
            "settings": { "widgetDefaults": { "opacity": 0.2 } },
            "widgets": [
                { "id": "a", "window": { "opacity": 0.2 } },
                { "id": "b", "window": { "opacity": 0.5 } }
            ]
        });
        let v8 = migrate_v7_to_v8(v7);
        assert_eq!(v8["widgets"][0]["window"]["opacity"], 0.08);
        assert_eq!(v8["widgets"][1]["window"]["opacity"], 0.5);
        assert_eq!(v8["settings"]["widgetDefaults"]["opacity"], 0.08);
    }

    #[test]
    fn the_v7_fixture_migrates_to_the_current_version() {
        let value: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/config_v7.json")).unwrap();
        let migrated = migrate(value).unwrap();
        assert_eq!(migrated.from_version, 7);
        let config: super::super::schema::Config = serde_json::from_value(migrated.value).unwrap();
        let opacities: Vec<f64> = config.widgets.iter().map(|w| w.window.opacity).collect();
        assert_eq!(opacities, vec![0.08, 0.8]);
    }

    #[test]
    fn v8_to_v9_adds_the_ticket_prefix_but_keeps_one_already_set() {
        let v9 = migrate_v8_to_v9(json!({ "settings": {} }));
        assert_eq!(v9["settings"]["ticketPrefix"], "[Deskboard]");
        let kept = migrate_v8_to_v9(json!({ "settings": { "ticketPrefix": "DB:" } }));
        assert_eq!(kept["settings"]["ticketPrefix"], "DB:");
        assert_eq!(migrate_v8_to_v9(json!({})), json!({}));
    }

    #[test]
    fn the_v8_fixture_keeps_every_widget_module_and_task() {
        let value: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/config_v8.json")).unwrap();
        let before: super::super::schema::Config = {
            let mut old = value.clone();
            old["version"] = json!(CURRENT_VERSION);
            serde_json::from_value(old).unwrap()
        };
        let migrated = migrate(value).unwrap();
        assert_eq!(migrated.from_version, 8);
        let config: super::super::schema::Config = serde_json::from_value(migrated.value).unwrap();
        assert_eq!(config.settings.ticket_prefix, "[Deskboard]");
        assert_eq!(config.widgets, before.widgets);
        assert!(config.widgets.iter().flat_map(|w| &w.modules).all(|m| {
            m.tickets.service == super::super::schema::TicketService::None
                && m.tasks.iter().all(|t| t.ticket.is_none())
        }));
    }

    #[test]
    fn the_real_chain_covers_every_version() {
        assert_eq!(MIGRATIONS.len() as u32, CURRENT_VERSION - 1);
    }

    #[test]
    fn the_v1_fixture_migrates_to_the_current_version() {
        let value: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/config_v1.json")).unwrap();
        let migrated = migrate(value).unwrap();
        assert_eq!(migrated.value["version"], CURRENT_VERSION);
        serde_json::from_value::<super::super::schema::Config>(migrated.value).unwrap();
    }
}
