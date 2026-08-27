//! Wapp — contenedor de WhatsApp Web para macOS.

mod config;
mod shortcuts;
mod window;

#[cfg(target_os = "macos")]
mod appnap;

#[cfg(target_os = "macos")]
use tauri::RunEvent;
use tauri::{Manager, WindowEvent};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let handle = app.handle().clone();

            // Antes que nada: sin esto macOS suspende el proceso en segundo plano y
            // se cae la sesion, que es el problema que esta app viene a resolver.
            #[cfg(target_os = "macos")]
            appnap::disable_app_nap();

            let settings = config::Settings::load(&handle);
            window::create(&handle)?;
            shortcuts::register(&handle, &settings);
            app.manage(settings);

            Ok(())
        })
        .on_window_event(|window, event| {
            // Cerrar esconde, no mata. La sesion vive en el webview: destruir la
            // ventana significaria volver a escanear el QR.
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == window::MAIN {
                    api.prevent_close();
                    window::hide(window.app_handle());
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("no pude construir Wapp")
        .run(|_app, _event| {
            // Clic en el icono del Dock con la ventana escondida.
            #[cfg(target_os = "macos")]
            if let RunEvent::Reopen { .. } = _event {
                window::show_and_focus(_app);
            }
        });
}
