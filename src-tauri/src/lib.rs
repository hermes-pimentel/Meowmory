mod archive;
mod classify;
mod clipboard;
mod commands;
mod fsx;
mod hotkey;
mod images;
mod limits;
mod mainwin;
mod markdown;
mod material;
mod model;
mod panel;
mod placement;
mod privacy;
mod recent;
mod settings;
mod store;
mod tray;

use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_global_shortcut::ShortcutState;

pub fn run() {
    let builder = tauri::Builder::default();
    // Instância única só no app instalado; a de desenvolvimento roda ao lado dela.
    #[cfg(not(debug_assertions))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
        mainwin::open(app)
    }));
    builder
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        panel::toggle_at_cursor(app);
                    }
                })
                .build(),
        )
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .plugin(tauri_plugin_opener::init())
        .manage(panel::PanelState::default())
        .setup(|app| {
            setup(app.handle())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_recent,
            commands::list_history,
            commands::clip_content,
            commands::copy_clip,
            commands::delete_clip,
            commands::get_settings,
            commands::set_settings,
            commands::preview_prune,
            commands::open_archive_dir,
            commands::reveal_clip,
            commands::open_link,
            commands::hide_panel,
            commands::open_main,
            commands::set_paused,
            commands::sync_theme,
        ])
        .build(tauri::generate_context!())
        .expect("o Meowmory não conseguiu iniciar")
        .run(|_app, event| {
            // Fechar a janela não encerra o app: ele fica na bandeja. Só "Sair" encerra.
            if let tauri::RunEvent::ExitRequested {
                code: None, api, ..
            } = event
            {
                api.prevent_exit();
            }
        });
}

fn setup(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let data = match std::env::var_os("MEOWMORY_DATA_DIR") {
        Some(d) => d.into(),
        None => app.path().app_local_data_dir()?,
    };
    let archive = match std::env::var_os("MEOWMORY_ARCHIVE_DIR") {
        Some(d) => d.into(),
        None => app.path().document_dir()?.join("Meowmory"),
    };
    std::fs::create_dir_all(&data)?;
    std::fs::create_dir_all(&archive)?;
    let scope = app.asset_protocol_scope();
    scope.allow_directory(&data, true)?;
    scope.allow_directory(&archive, true)?;

    let st = store::Store::open(store::Paths {
        data,
        archive: archive.clone(),
    });
    let (first_run, hotkey, paused, autostart) = (
        st.first_run,
        st.settings.hotkey,
        st.settings.paused,
        st.settings.autostart,
    );
    if first_run {
        st.save_settings()?;
    }
    app.manage(Mutex::new(st));

    // A pasta pode ter milhares de arquivos: varre em segundo plano, sem a trava.
    let handle = app.clone();
    std::thread::spawn(move || {
        let scanned = archive::Archive::scan(&archive);
        commands::with(&handle, |s| {
            s.archive.install(scanned);
            s.prune(chrono::Local::now().fixed_offset());
            s.clean_thumbs();
        });
        let _ = handle.emit(clipboard::EVENT_CHANGED, ());
    });

    tray::create(app, paused, commands::with(app, |s| s.settings.language))?;
    let ok = hotkey::apply(app, None, hotkey);
    commands::with(app, |s| s.hotkey_ok = ok);
    if first_run && autostart && !cfg!(debug_assertions) {
        let _ = app.autolaunch().enable();
    }
    clipboard::spawn_watcher(app.clone());
    if !std::env::args().any(|a| a == "--autostart") {
        mainwin::open(app);
    }
    Ok(())
}
