//! Construccion y control de la ventana principal.

use tauri::webview::{NewWindowResponse, WebviewWindowBuilder};
use tauri::{AppHandle, Manager, Runtime, Url, WebviewWindow};
use tauri_plugin_opener::OpenerExt;

pub const MAIN: &str = "main";

/// Construye la ventana principal a partir de la definicion de tauri.conf.json
/// (que tiene `"create": false` justo para que la creemos aqui) y le engancha los
/// manejadores de navegacion, que no se pueden expresar en el archivo de config.
pub fn create<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<WebviewWindow<R>> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|w| w.label == MAIN)
        .cloned()
        .expect("falta la ventana 'main' en tauri.conf.json");

    let nav_handle = app.clone();
    let popup_handle = app.clone();

    WebviewWindowBuilder::from_config(app, &config)?
        // Navegacion dentro de la ventana: cualquier cosa que no sea WhatsApp se va al
        // navegador. Sin esto, un enlace de un chat te deja atrapado en una ventana sin
        // barra de direcciones y sin boton de atras.
        .on_navigation(move |url| {
            if is_whatsapp(url) {
                return true;
            }
            open_externally(&nav_handle, url.as_str());
            false
        })
        // Y esta es la otra mitad: WhatsApp Web abre los enlaces de los chats con
        // target="_blank", que no pasa por on_navigation sino por window.open.
        .on_new_window(move |url, _features| {
            open_externally(&popup_handle, url.as_str());
            NewWindowResponse::Deny
        })
        .build()
}

/// Trae la ventana al frente, la desminimiza y le da foco.
pub fn show_and_focus<R: Runtime>(app: &AppHandle<R>) {
    // En macOS, si la app no esta activa, set_focus por si solo no la trae adelante.
    #[cfg(target_os = "macos")]
    let _ = app.show();

    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// La esconde si ya la estas viendo; si no, la trae al frente.
///
/// Uso "visible Y con foco" en vez de solo "visible" a proposito: si la ventana esta
/// abierta pero detras de otra app, lo que quieres del atajo es traerla, no esconderla.
pub fn toggle<R: Runtime>(app: &AppHandle<R>) {
    let Some(window) = app.get_webview_window(MAIN) else {
        return;
    };
    let visible = window.is_visible().unwrap_or(false);
    let focused = window.is_focused().unwrap_or(false);

    if visible && focused {
        let _ = window.hide();
    } else {
        show_and_focus(app);
    }
}

/// Esconde la ventana en vez de destruirla, para que cerrar con Cmd+W o con el boton
/// rojo no mate el proceso ni la sesion.
pub fn hide<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.hide();
    }
}

fn is_whatsapp(url: &Url) -> bool {
    match url.scheme() {
        // Estos son internos del webview (about:blank al arrancar, blobs de adjuntos).
        "about" | "blob" | "data" => return true,
        "http" | "https" => {}
        // mailto:, tel:, facetime: y demas los manda el sistema, no navegamos a ellos.
        _ => return false,
    }

    let Some(host) = url.host_str() else {
        return false;
    };
    let host = host.to_ascii_lowercase();

    ["whatsapp.com", "whatsapp.net"]
        .iter()
        .any(|d| host == *d || host.ends_with(&format!(".{d}")))
}

fn open_externally<R: Runtime>(app: &AppHandle<R>, url: &str) {
    if let Err(e) = app.opener().open_url(url, None::<&str>) {
        eprintln!("[wapp] no pude abrir {url} en el navegador: {e}");
    }
}
