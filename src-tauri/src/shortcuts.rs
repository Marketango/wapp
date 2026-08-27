//! Atajos globales.
//!
//! Aviso que vale la pena tener presente: un atajo *global* captura la combinacion en
//! todo el sistema. `Cmd+Shift+W` es "cerrar todas las ventanas" en Finder y Safari,
//! asi que al registrarlo dejas de tenerlo en el resto del Mac. Se cambia en
//! `settings.json` sin recompilar.

use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
use tauri::{AppHandle, Runtime};

use crate::config::Settings;

/// Registra los atajos. Un fallo aqui no es fatal: lo mas comun es que otra app ya
/// tenga la combinacion tomada, y en ese caso prefiero que Wapp abra igual y te lo
/// diga en consola, no que no arranque.
pub fn register<R: Runtime>(app: &AppHandle<R>, settings: &Settings) {
    let combo = settings.shortcut_toggle_window.clone();
    let handle = app.clone();

    let result = app
        .global_shortcut()
        .on_shortcut(combo.as_str(), move |_app, _shortcut, event| {
            // El handler se dispara al presionar Y al soltar; sin este filtro el
            // toggle se ejecutaria dos veces y la ventana quedaria como estaba.
            if event.state == ShortcutState::Pressed {
                crate::window::toggle(&handle);
            }
        });

    match result {
        Ok(()) => println!("[wapp] atajo de ventana registrado: {combo}"),
        Err(e) => eprintln!(
            "[wapp] no pude registrar el atajo de ventana '{combo}': {e}. \
             Puede que otra app lo tenga tomado — cambialo en settings.json."
        ),
    }
}
