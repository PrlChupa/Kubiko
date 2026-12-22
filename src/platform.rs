//! The few things that differ between desktop and Android.

use std::path::PathBuf;

#[cfg(target_os = "android")]
mod imp {
    use macroquad::miniquad::native::android::{attach_jni_env, ACTIVITY};
    use macroquad::miniquad::{call_object_method, call_void_method, get_utf_str};

    pub fn vibrate(ms: u32) {
        unsafe {
            let env = attach_jni_env();
            call_void_method!(env, ACTIVITY, "vibrate", "(I)V", ms as i32);
        }
    }

    pub fn to_background() {
        unsafe {
            let env = attach_jni_env();
            call_void_method!(env, ACTIVITY, "toBack", "()V");
        }
    }

    fn string(method: &str) -> String {
        unsafe {
            let env = attach_jni_env();
            let obj = call_object_method!(env, ACTIVITY, method, "()Ljava/lang/String;");
            get_utf_str!(env, obj)
        }
    }

    pub fn data_dir() -> Option<std::path::PathBuf> {
        Some(string("dataDir").into())
    }

    pub fn locale() -> String {
        string("localeCode")
    }
}

#[cfg(not(target_os = "android"))]
mod imp {
    pub fn vibrate(_ms: u32) {}

    pub fn to_background() {}

    pub fn data_dir() -> Option<std::path::PathBuf> {
        let base = std::env::var_os("APPDATA")
            .or_else(|| std::env::var_os("XDG_DATA_HOME"))
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share"))
            })?;
        Some(base.join("kubiko"))
    }

    pub fn locale() -> String {
        #[cfg(windows)]
        {
            extern "system" {
                fn GetUserDefaultLocaleName(name: *mut u16, len: i32) -> i32;
            }
            let mut buf = [0u16; 85];
            let n = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
            if n > 1 {
                return String::from_utf16_lossy(&buf[..n as usize - 1]);
            }
        }
        std::env::var("LANG").unwrap_or_default()
    }
}

pub use imp::{locale, to_background, vibrate};

fn save_path() -> Option<PathBuf> {
    imp::data_dir().map(|d| d.join("save.txt"))
}

pub fn load() -> String {
    save_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default()
}

/// Write through a temporary file so a killed app never leaves half a save.
pub fn store(text: &str) {
    let Some(path) = save_path() else { return };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let tmp = path.with_extension("tmp");
    if std::fs::write(&tmp, text).is_ok() {
        let _ = std::fs::rename(&tmp, &path);
    }
}
