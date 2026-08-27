//! Desactiva App Nap para el proceso de Wapp.
//!
//! Por que `beginActivityWithOptions:` y no `NSAppSleepDisabled`:
//!
//! `NSAppSleepDisabled` no es una clave de Info.plist, es un *user default*. Se
//! activa con `defaults write co.marketango.wapp NSAppSleepDisabled -bool YES` y el
//! sistema lo lee al arrancar el proceso, antes de que la app pueda escribirlo. O sea:
//! es justo el comando manual que hay que recordar, que es lo que queriamos evitar.
//!
//! `NSProcessInfo.beginActivityWithOptions:reason:` lo resuelve desde dentro, en el
//! arranque, sin configuracion externa.
//!
//! Sobre la opcion elegida: `UserInitiatedAllowingIdleSystemSleep` apaga App Nap sobre
//! Wapp pero deja que el Mac duerma normal por inactividad o al cerrar la tapa. La
//! variante `UserInitiated` ademas impide que el sistema duerma — si alguna vez quieres
//! eso, es cambiar la constante de abajo y nada mas.
//!
//! Ojo: esto protege al *proceso*. La suspension del WKWebView cuando la ventana esta
//! oculta es un mecanismo distinto y se apaga con `backgroundThrottling: "disabled"`
//! en tauri.conf.json. Hacen falta los dos.

use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};

const REASON: &str = "Wapp mantiene viva la conexion de WhatsApp Web en segundo plano";

pub fn disable_app_nap() {
    let options = NSActivityOptions::UserInitiatedAllowingIdleSystemSleep;
    let reason = NSString::from_str(REASON);
    let token = NSProcessInfo::processInfo().beginActivityWithOptions_reason(options, &reason);

    // La actividad dura mientras el token siga vivo, y aqui queremos que dure todo el
    // proceso. Filtrarlo a proposito es la forma mas simple y correcta de expresar eso:
    // no hay ningun punto del ciclo de vida en el que quisieramos llamar a endActivity.
    std::mem::forget(token);

    println!("[wapp] App Nap desactivado (NSActivityUserInitiatedAllowingIdleSystemSleep)");
}
