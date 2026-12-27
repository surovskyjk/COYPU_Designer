//! Lists the commands that the page may call. Each one needs a permission in `capabilities/default.json`.

const COMMANDS: [&str; 12] = [
    "start",
    "save_settings",
    "new_calculation",
    "open_calculation",
    "save_calculation",
    "set_changed",
    "close_window",
    "evaluate_item",
    "review",
    "methods",
    "examples",
    "export",
];

fn main() {
    let commands = tauri_build::AppManifest::new().commands(&COMMANDS);
    if let Err(error) = tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands)) {
        println!("cargo::error={error:#}");
    }
}
