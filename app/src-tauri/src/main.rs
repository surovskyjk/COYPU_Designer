//! The desktop app of COYPU Designer.
//!
//! The page shows forms, results and formulas. This side calculates, reads and writes files, and opens the file
//! dialogs. The page never learns or sends a path, and nothing here uses the network.

// Without this a console window opens beside the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
mod dialog;
mod failure;
mod session;
mod settings;

use std::path::PathBuf;

use tauri::{Emitter, Manager, WindowEvent};

use commands::Shared;

fn main() {
    let app = tauri::Builder::default()
        .setup(|app| {
            let settings = settings::file(app.handle());
            if let Some(window) = app.get_webview_window("main") {
                let theme = settings::read(settings.as_deref()).theme;
                // Before the page is there, so that it begins in the right colours.
                window.set_theme(theme.of_window())?;
            }
            // Windows gives the path here when a user opens a calculation from its folder.
            let file = std::env::args_os().nth(1).map(PathBuf::from);
            app.manage(Shared::new(settings, file));
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let shared = window.state::<Shared>();
                // The page asks the user what happens to the unsaved work, and closes the window by a command.
                if shared.may_close() || window.emit("close-requested", ()).is_err() {
                    return;
                }
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::start,
            commands::save_settings,
            commands::new_calculation,
            commands::open_calculation,
            commands::save_calculation,
            commands::set_changed,
            commands::close_window,
            commands::evaluate_item,
            commands::review,
            commands::methods,
            commands::examples,
            commands::export,
        ])
        .run(tauri::generate_context!());
    if let Err(error) = app {
        // Without a window there is no other place for it.
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}
