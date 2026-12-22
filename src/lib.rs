mod app;
mod audio;
mod draw;
pub mod game;
mod i18n;
mod platform;
mod record;
mod settings;
mod splash;

use macroquad::prelude::*;

pub fn config() -> Conf {
    Conf {
        window_title: "Kubiko".into(),
        window_width: 450,
        window_height: 810,
        high_dpi: true,
        sample_count: 4,
        icon: Some(macroquad::miniquad::conf::Icon {
            small: *include_bytes!("../assets/icon/16.rgba"),
            medium: *include_bytes!("../assets/icon/32.rgba"),
            big: *include_bytes!("../assets/icon/64.rgba"),
        }),
        ..Default::default()
    }
}

pub async fn run() {
    let mut app = app::App::new().await;
    while !app.should_quit() {
        app.update_audio().await;
        app.frame();
        next_frame().await;
    }
}

/// Entry point called by the Android activity.
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn quad_main() {
    macroquad::Window::from_config(config(), run());
}
