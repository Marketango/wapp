// Wapp — WhatsApp Web en su propia ventana de macOS.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    wapp_lib::run();
}
