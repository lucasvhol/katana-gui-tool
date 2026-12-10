// Release builds are GUI-subsystem apps on Windows, so no console window opens.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    kanata_studio_lib::run();
}
