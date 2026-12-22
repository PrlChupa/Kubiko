// No console window behind the game on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    macroquad::Window::from_config(kubiko::config(), kubiko::run());
}
