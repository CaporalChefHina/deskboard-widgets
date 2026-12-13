//! Notification-area icon and its menu.
//!
//! [`menu_entries`] describes the menu as plain data (unit-tested); [`build_menu`] turns it
//! into Tauri menu items. The menu is rebuilt whenever the config changes (language, lock).

use tauri::menu::{CheckMenuItem, IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Wry};
use tauri_plugin_autostart::ManagerExt;

use crate::config::{Config, ConfigStore};
use crate::edit_mode::{is_editing, set_editing};
use crate::i18n::{Language, t};
use crate::windows;

pub const TRAY_ID: &str = "main";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuId {
    NewWidget,
    ToggleWidgets,
    EditWidgets,
    Settings,
    Autostart,
    Quit,
}

impl MenuId {
    const ALL: [Self; 6] = [
        Self::NewWidget,
        Self::ToggleWidgets,
        Self::EditWidgets,
        Self::Settings,
        Self::Autostart,
        Self::Quit,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::NewWidget => "new-widget",
            Self::ToggleWidgets => "toggle-widgets",
            Self::EditWidgets => "edit-widgets",
            Self::Settings => "settings",
            Self::Autostart => "autostart",
            Self::Quit => "quit",
        }
    }

    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|m| m.as_str() == id)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    Item {
        id: MenuId,
        label: &'static str,
        enabled: bool,
        /// `Some` for a check item.
        checked: Option<bool>,
    },
    Separator,
}

/// State the menu reflects.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuState {
    pub language: Language,
    pub editing: bool,
    pub autostart: bool,
}

impl MenuState {
    /// `autostart` comes from Windows (the Run registry entry), `editing` from the
    /// in-memory edit mode; neither is stored in the config.
    pub fn new(config: &Config, editing: bool, autostart: bool) -> Self {
        Self {
            language: config.settings.language,
            editing,
            autostart,
        }
    }
}

fn autostart_enabled(app: &AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

fn toggle_autostart(app: &AppHandle) -> Result<(), tauri_plugin_autostart::Error> {
    let launcher = app.autolaunch();
    if launcher.is_enabled()? {
        launcher.disable()
    } else {
        launcher.enable()
    }
}

/// The tray menu. Entries for features not shipped yet stay visible but disabled.
pub fn menu_entries(state: MenuState) -> Vec<Entry> {
    let lang = state.language;
    let item = |id, label, enabled| Entry::Item {
        id,
        label,
        enabled,
        checked: None,
    };
    let check = |id, label, enabled, checked| Entry::Item {
        id,
        label,
        enabled,
        checked: Some(checked),
    };
    vec![
        item(MenuId::NewWidget, t("Nouveau widget", lang), true),
        item(
            MenuId::ToggleWidgets,
            t("Afficher/masquer les widgets", lang),
            true,
        ),
        check(
            MenuId::EditWidgets,
            t("Modifier les widgets", lang),
            true,
            state.editing,
        ),
        Entry::Separator,
        item(MenuId::Settings, t("Paramètres", lang), true),
        check(
            MenuId::Autostart,
            t("Lancer au démarrage", lang),
            true,
            state.autostart,
        ),
        Entry::Separator,
        item(MenuId::Quit, t("Quitter", lang), true),
    ]
}

fn build_menu(app: &AppHandle, state: MenuState) -> tauri::Result<Menu<Wry>> {
    let mut items: Vec<Box<dyn IsMenuItem<Wry>>> = Vec::new();
    for entry in menu_entries(state) {
        match entry {
            Entry::Separator => items.push(Box::new(PredefinedMenuItem::separator(app)?)),
            Entry::Item {
                id,
                label,
                enabled,
                checked: None,
            } => items.push(Box::new(MenuItem::with_id(
                app,
                id.as_str(),
                label,
                enabled,
                None::<&str>,
            )?)),
            Entry::Item {
                id,
                label,
                enabled,
                checked: Some(checked),
            } => items.push(Box::new(CheckMenuItem::with_id(
                app,
                id.as_str(),
                label,
                enabled,
                checked,
                None::<&str>,
            )?)),
        }
    }
    let refs: Vec<&dyn IsMenuItem<Wry>> = items.iter().map(|i| i.as_ref()).collect();
    Menu::with_items(app, &refs)
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let config = app.state::<ConfigStore>().get();
    let mut builder = TrayIconBuilder::with_id(TRAY_ID)
        .tooltip("Deskboard")
        .menu(&build_menu(
            app,
            MenuState::new(&config, is_editing(app), autostart_enabled(app)),
        )?)
        .show_menu_on_left_click(true)
        .on_menu_event(on_menu_event);
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

/// Rebuilds the menu after a config change (language, lock state).
pub fn refresh(app: &AppHandle, config: &Config) -> tauri::Result<()> {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        tray.set_menu(Some(build_menu(
            app,
            MenuState::new(config, is_editing(app), autostart_enabled(app)),
        )?))?;
    }
    Ok(())
}

fn on_menu_event(app: &AppHandle, event: MenuEvent) {
    match MenuId::parse(event.id().as_ref()) {
        Some(MenuId::Settings) => {
            if let Err(e) = windows::open_settings(app) {
                eprintln!("could not open the settings window: {e}");
            }
        }
        Some(MenuId::NewWidget) => {
            if let Err(e) = windows::create_widget(app) {
                eprintln!("could not create a widget: {e}");
            }
        }
        Some(MenuId::Quit) => app.exit(0),
        Some(MenuId::ToggleWidgets) => {
            if let Err(e) = windows::toggle_widgets_visibility(app) {
                eprintln!("could not show or hide the widgets: {e}");
            }
        }
        Some(MenuId::EditWidgets) => set_editing(app, !is_editing(app)),
        Some(MenuId::Autostart) => {
            if let Err(e) = toggle_autostart(app) {
                eprintln!("could not change the launch at startup: {e}");
            }
            // Re-read the real state, whether the change worked or not.
            let config = app.state::<ConfigStore>().get();
            if let Err(e) = refresh(app, &config) {
                eprintln!("could not refresh the tray menu: {e}");
            }
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(language: Language) -> MenuState {
        MenuState {
            language,
            editing: true,
            autostart: false,
        }
    }

    fn ids(entries: &[Entry]) -> Vec<MenuId> {
        entries
            .iter()
            .filter_map(|e| match e {
                Entry::Item { id, .. } => Some(*id),
                Entry::Separator => None,
            })
            .collect()
    }

    #[test]
    fn lists_every_entry_of_the_spec_in_order() {
        assert_eq!(ids(&menu_entries(state(Language::Fr))), MenuId::ALL);
    }

    #[test]
    fn every_entry_is_enabled() {
        for entry in menu_entries(state(Language::Fr)) {
            if let Entry::Item { id, enabled, .. } = entry {
                assert!(enabled, "{id:?}");
            }
        }
    }

    #[test]
    fn check_items_reflect_the_state() {
        let entries = menu_entries(state(Language::Fr));
        assert!(entries.contains(&Entry::Item {
            id: MenuId::EditWidgets,
            label: "Modifier les widgets",
            enabled: true,
            checked: Some(true),
        }));
    }

    #[test]
    fn labels_follow_the_language() {
        let entries = menu_entries(state(Language::En));
        let Some(Entry::Item { label, .. }) = entries.last() else {
            panic!()
        };
        assert_eq!(*label, "Quit");
    }

    #[test]
    fn menu_ids_round_trip() {
        for id in MenuId::ALL {
            assert_eq!(MenuId::parse(id.as_str()), Some(id));
        }
        assert_eq!(MenuId::parse("nope"), None);
    }
}
