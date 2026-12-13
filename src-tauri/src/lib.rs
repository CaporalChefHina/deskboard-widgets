pub mod actions;
pub mod config;
pub mod desktop;
pub mod drag;
pub mod edit_mode;
pub mod error;
pub mod expand;
pub mod grid;
pub mod i18n;
pub mod icons;
pub mod images;
pub mod layout;
pub mod linear;
pub mod links;
pub mod mcp;
pub mod memory;
pub mod motion;
pub mod placement;
pub mod resize;
pub mod stay_visible;
pub mod tickets;
pub mod tray;
pub mod vibrancy;
pub mod wallpaper;
pub mod windows;

use tauri::{Manager, RunEvent};

use config::ConfigStore;
use config::schema::{Config, Settings};
use config::store::{CONFIG_DIR_ENV, resolve_config_dir};

/// Passed by the Windows Run entry, to tell a login start from a manual one.
const AUTOSTART_ARG: &str = "--autostart";

fn first_launch_config() -> Config {
    Config {
        settings: Settings {
            language: i18n::system_language(),
            ..Settings::default()
        },
        ..Config::default()
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Must be registered first: a second launch hands over to the running instance.
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            if let Err(e) = windows::open_settings(app) {
                eprintln!("could not open the settings window: {e}");
            }
        }))
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .app_name(if cfg!(debug_assertions) {
                    "Deskboard Dev"
                } else {
                    "Deskboard"
                })
                .arg(AUTOSTART_ARG)
                .build(),
        )
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        // The desktop wallpaper, drawn and refracted behind widgets (liquid glass).
        // Decoding and scaling a wallpaper takes a moment: off the event loop.
        .register_asynchronous_uri_scheme_protocol(wallpaper::SCHEME, |ctx, _request, responder| {
            let app = ctx.app_handle().clone();
            std::thread::spawn(move || {
                let max = app
                    .available_monitors()
                    .unwrap_or_default()
                    .iter()
                    .fold((1920, 1080), |(w, h), m| {
                        (w.max(m.size().width), h.max(m.size().height))
                    });
                let cache = &app.state::<wallpaper::WallpaperCache>().0;
                responder.respond(wallpaper::serve(cache, max));
            });
        })
        // Images of task descriptions, read from the app's own folder only.
        .register_uri_scheme_protocol(images::SCHEME, |ctx, request| {
            let dir = &ctx.app_handle().state::<images::ImagesDir>().0;
            images::serve(dir, request.uri().path())
        })
        .setup(|app| {
            let dir = resolve_config_dir(
                std::env::var_os(CONFIG_DIR_ENV),
                &app.path().app_data_dir()?,
                cfg!(debug_assertions),
            );
            app.manage(linear::cache::LinearCache::load(&dir));
            app.manage(images::ImagesDir::in_config_dir(&dir));
            app.manage(wallpaper::WallpaperCache::in_config_dir(&dir));
            app.manage(linear::sync::SyncState::default());
            let store = ConfigStore::load(dir, first_launch_config)?;
            let no_widgets = store.get().widgets.is_empty();
            app.manage(store);
            app.manage(drag::DragState::default());
            app.manage(motion::Motions::default());
            app.manage(icons::IconMotion::default());
            app.manage(expand::Expanded::default());
            app.manage(windows::GridState::default());
            app.manage(windows::EditorRequests::default());
            app.manage(edit_mode::EditMode::default());
            app.manage(vibrancy::VibrancyState::default());
            app.manage(linear::LinearState::new(
                linear::client::LinearClient::new(linear::client::LINEAR_ENDPOINT),
                Box::new(linear::secret::KeyringStore::for_app(
                    &app.config().identifier,
                )),
            ));
            app.manage(tickets::GithubState::new(
                tickets::github::GithubClient::new(tickets::github::GITHUB_API),
                Box::new(linear::secret::KeyringStore::for_app_user(
                    &app.config().identifier,
                    linear::secret::KeyringStore::GITHUB_USER,
                )),
            ));
            tray::create(app.handle())?;
            windows::restore_widgets(app.handle())?;
            linear::sync::start(app.handle().clone());
            mcp::serve(app.handle().clone());
            // At login, stay in the tray; on a manual first launch, show the settings.
            let from_autostart = std::env::args().any(|a| a == AUTOSTART_ARG);
            if no_widgets && !from_autostart {
                windows::open_settings(app.handle())?;
            }
            Ok(())
        })
        .on_window_event(windows::on_window_event)
        .invoke_handler(tauri::generate_handler![
            config::get_config,
            config::save_config,
            config::update_settings,
            config::create_widget,
            config::grid_cell,
            mcp::mcp_exe_path,
            images::save_image,
            wallpaper::wallpaper_info,
            config::duplicate_widget,
            config::delete_widget,
            resize::start_resize,
            config::open_widget_config,
            config::take_editor_request,
            config::update_widget,
            edit_mode::get_edit_mode,
            edit_mode::set_edit_mode,
            drag::start_drag,
            expand::set_expanded,
            links::open_url,
            actions::run_action,
            linear::linear_status,
            linear::set_linear_key,
            linear::delete_linear_key,
            linear::sync::linear_snapshot,
            linear::sync::refresh_linear,
            linear::sync::list_linear_projects,
            tickets::github_status,
            tickets::set_github_token,
            tickets::delete_github_token,
            tickets::create_task_ticket,
            vibrancy::vibrancy_supported
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_app, event| {
            // Closing the last window keeps Deskboard in the tray; only "Quit" exits.
            if let RunEvent::ExitRequested {
                code: None, api, ..
            } = event
            {
                api.prevent_exit();
            }
        });
}
