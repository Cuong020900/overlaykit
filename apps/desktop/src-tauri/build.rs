fn main() {
    let commands = tauri_build::AppManifest::new().commands(&[
        "snapshot",
        "rendered",
        "draw_create",
        "draw_undo",
        "draw_exit",
        "get_settings",
        "save_settings",
        "get_token",
        "regenerate_token",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands)).expect("tauri build failed");
}
