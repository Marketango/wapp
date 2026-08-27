//! Ajustes de usuario, en JSON plano dentro del directorio de configuracion de la app.
//!
//! En macOS eso es `~/Library/Application Support/co.marketango.wapp/settings.json`.
//! Se lee al arrancar; si no existe se escribe con los valores por defecto para que
//! el archivo este ahi y sea facil de editar a mano.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Runtime};

pub const FILE_NAME: &str = "settings.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    /// Atajo global que trae la ventana al frente, o la esconde si ya esta al frente.
    pub shortcut_toggle_window: String,
    /// Atajo global que alterna el silencio sin abrir la ventana. (Bloque 4.)
    pub shortcut_toggle_mute: String,
    /// Si esta en silencio, seguir actualizando el badge del Dock igual. (Bloque 4.)
    pub badge_while_muted: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            shortcut_toggle_window: "CmdOrCtrl+Shift+W".to_string(),
            shortcut_toggle_mute: "CmdOrCtrl+Shift+M".to_string(),
            badge_while_muted: true,
        }
    }
}

impl Settings {
    pub fn load<R: Runtime>(app: &AppHandle<R>) -> Self {
        let Some(path) = Self::path(app) else {
            eprintln!("[wapp] no pude resolver el directorio de configuracion; uso los ajustes por defecto");
            return Self::default();
        };

        match std::fs::read_to_string(&path) {
            Ok(raw) => match serde_json::from_str::<Self>(&raw) {
                Ok(settings) => settings,
                Err(e) => {
                    // No sobrescribo el archivo: si lo editaste a mano y quedo mal,
                    // prefiero que lo veas en consola a que te lo borre en silencio.
                    eprintln!("[wapp] {} tiene JSON invalido ({e}); uso los ajustes por defecto", path.display());
                    Self::default()
                }
            },
            Err(_) => {
                let settings = Self::default();
                settings.save(app);
                settings
            }
        }
    }

    pub fn save<R: Runtime>(&self, app: &AppHandle<R>) {
        let Some(path) = Self::path(app) else { return };
        if let Some(parent) = path.parent() {
            if let Err(e) = std::fs::create_dir_all(parent) {
                eprintln!("[wapp] no pude crear {}: {e}", parent.display());
                return;
            }
        }
        match serde_json::to_string_pretty(self) {
            Ok(json) => {
                if let Err(e) = std::fs::write(&path, json) {
                    eprintln!("[wapp] no pude escribir {}: {e}", path.display());
                }
            }
            Err(e) => eprintln!("[wapp] no pude serializar los ajustes: {e}"),
        }
    }

    fn path<R: Runtime>(app: &AppHandle<R>) -> Option<PathBuf> {
        app.path().app_config_dir().ok().map(|d| d.join(FILE_NAME))
    }
}
