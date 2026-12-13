//! Edit mode, per widget: a widget is locked until the user opens its padlock. Unlocked,
//! it can be dragged by its title bar (see `drag.rs`), resized by family or removed.
//! The tray entry unlocks or locks every widget at once. The state is not persisted:
//! every launch starts with all widgets locked.

use std::collections::BTreeSet;
use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager, State};

use crate::config::ConfigStore;

/// Event sent to every window with the ids of the unlocked widgets (`string[]`).
pub const EDIT_MODE_EVENT: &str = "edit-mode-changed";

#[derive(Default)]
pub struct EditMode(Mutex<BTreeSet<String>>);

impl EditMode {
    fn ids(&self) -> BTreeSet<String> {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn update(&self, change: impl FnOnce(&mut BTreeSet<String>)) {
        change(&mut self.0.lock().unwrap_or_else(|e| e.into_inner()));
    }
}

/// Whether at least one widget is unlocked (the tray check mark).
pub fn is_editing(app: &AppHandle) -> bool {
    !app.state::<EditMode>().ids().is_empty()
}

pub fn is_widget_editing(app: &AppHandle, id: &str) -> bool {
    app.state::<EditMode>().ids().contains(id)
}

/// Unlocks every widget, or locks them all (tray entry).
pub fn set_editing(app: &AppHandle, editing: bool) {
    let ids: BTreeSet<String> = if editing {
        let config = app.state::<ConfigStore>().get();
        config.widgets.into_iter().map(|w| w.id).collect()
    } else {
        BTreeSet::new()
    };
    app.state::<EditMode>().update(|set| *set = ids);
    broadcast(app);
}

/// Unlocks or locks one widget.
pub fn set_widget_editing(app: &AppHandle, id: &str, editing: bool) {
    app.state::<EditMode>().update(|set| {
        if editing {
            set.insert(id.to_owned());
        } else {
            set.remove(id);
        }
    });
    broadcast(app);
}

/// Tells every window and refreshes the tray check mark.
fn broadcast(app: &AppHandle) {
    let ids: Vec<String> = app.state::<EditMode>().ids().into_iter().collect();
    if let Err(e) = app.emit(EDIT_MODE_EVENT, ids) {
        eprintln!("could not broadcast the edit mode: {e}");
    }
    let config = app.state::<ConfigStore>().get();
    if let Err(e) = crate::tray::refresh(app, &config) {
        eprintln!("could not refresh the tray menu: {e}");
    }
}

/// Ids of the unlocked widgets.
#[tauri::command]
pub fn get_edit_mode(state: State<'_, EditMode>) -> Vec<String> {
    state.ids().into_iter().collect()
}

/// Locks or unlocks one widget, or every widget when `id` is absent.
#[tauri::command]
pub fn set_edit_mode(app: AppHandle, id: Option<String>, editing: bool) {
    match id {
        Some(id) => set_widget_editing(&app, &id, editing),
        None => set_editing(&app, editing),
    }
}
