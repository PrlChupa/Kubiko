//! The few things that differ between desktop, Android and the browser.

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

    pub const CAN_UPDATE: bool = true;

    pub fn download(url: &str, path: &std::path::Path) {
        with_strings("download", &[url, &path.to_string_lossy()]);
    }

    /// Hands the file to the system, which asks the player and restarts us.
    pub fn install(path: &std::path::Path) -> Option<bool> {
        with_strings("install", &[&path.to_string_lossy()]);
        Some(false)
    }

    pub fn remove_replaced() {}

    /// Calls an activity method that takes one or two strings.
    fn with_strings(method: &str, args: &[&str]) {
        unsafe {
            let env = attach_jni_env();
            let java = |s: &str| {
                let s = std::ffi::CString::new(s).unwrap_or_default();
                ((**env).NewStringUTF.unwrap())(env, s.as_ptr())
            };
            match args {
                [a] => { call_void_method!(env, ACTIVITY, method, "(Ljava/lang/String;)V", java(a)); }
                [a, b] => {
                    call_void_method!(env, ACTIVITY, method, "(Ljava/lang/String;Ljava/lang/String;)V", java(a), java(b));
                }
                _ => {}
            }
        }
    }

    fn string(method: &str) -> String {
        unsafe {
            let env = attach_jni_env();
            let obj = call_object_method!(env, ACTIVITY, method, "()Ljava/lang/String;");
            get_utf_str!(env, obj)
        }
    }

    /// The launcher icon follows once the game leaves the screen.
    pub fn set_icon(theme: usize) {
        unsafe {
            let env = attach_jni_env();
            call_void_method!(env, ACTIVITY, "setIcon", "(I)V", theme as i32);
        }
    }

    pub fn startup_icon() -> Option<macroquad::miniquad::conf::Icon> {
        None
    }

    pub fn data_dir() -> Option<std::path::PathBuf> {
        Some(string("dataDir").into())
    }

    pub fn locale() -> String {
        string("localeCode")
    }
}

/// The browser: `web/page.html` provides these functions.
#[cfg(target_arch = "wasm32")]
mod imp {
    use std::path::{Path, PathBuf};

    extern "C" {
        /// Copies the save (0) or the locale (1) if it fits; returns its length.
        fn kubiko_read(what: u32, to: *mut u8, room: usize) -> usize;
        fn kubiko_store(text: *const u8, len: usize);
        fn kubiko_vibrate(ms: u32);
        fn kubiko_theme(theme: u32);
    }

    /// The engine's loader compares this with the version of the page's code.
    #[no_mangle]
    pub extern "C" fn kubiko_crate_version() -> u32 {
        1
    }

    fn read(what: u32) -> String {
        let mut bytes = vec![0; 16 * 1024];
        let len = unsafe { kubiko_read(what, bytes.as_mut_ptr(), bytes.len()) };
        bytes.truncate(len);
        String::from_utf8(bytes).unwrap_or_default()
    }

    pub fn load() -> String {
        read(0)
    }

    pub fn locale() -> String {
        read(1)
    }

    pub fn store(text: &str) {
        unsafe { kubiko_store(text.as_ptr(), text.len()) }
    }

    pub fn vibrate(ms: u32) {
        unsafe { kubiko_vibrate(ms) }
    }

    /// The page and its tab take the colors of the theme.
    pub fn set_icon(theme: usize) {
        unsafe { kubiko_theme(theme as u32) }
    }

    pub fn startup_icon() -> Option<macroquad::miniquad::conf::Icon> {
        None
    }

    pub fn to_background() {}

    /// A page is as new as its file.
    pub const CAN_UPDATE: bool = false;
    pub fn download(_url: &str, _path: &Path) {}
    pub fn install(_path: &Path) -> Option<bool> {
        None
    }
    pub fn remove_replaced() {}
    pub fn data_dir() -> Option<PathBuf> {
        None
    }
}

#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
mod imp {
    use macroquad::miniquad::conf::Icon;

    pub fn vibrate(_ms: u32) {}

    pub fn to_background() {}

    pub const CAN_UPDATE: bool = cfg!(windows);

    /// Windows brings its own curl, so the game needs no network code.
    pub fn download(url: &str, path: &std::path::Path) {
        use crate::update::with;
        let (url, path) = (url.to_string(), path.to_path_buf());
        std::thread::spawn(move || {
            let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
            let mut curl = std::process::Command::new(std::path::Path::new(&root).join("System32").join("curl.exe"));
            curl.args(["--fail", "--silent", "--location", "--proto", "=https", "--connect-timeout", "10"])
                .args(["--max-time", "600", "--max-filesize", "100000000", "--output"])
                .arg(with(&path, "part"))
                .arg(&url);
            #[cfg(windows)]
            std::os::windows::process::CommandExt::creation_flags(&mut curl, 0x0800_0000); // no console window
            let done = curl.status().is_ok_and(|s| s.success()) && std::fs::rename(with(&path, "part"), &path).is_ok();
            if !done {
                let _ = std::fs::write(with(&path, "err"), "");
            }
        });
    }

    /// Where the running program goes while a new one takes its place.
    fn replaced(program: &std::path::Path) -> std::path::PathBuf {
        crate::update::with(program, "replaced")
    }

    /// Puts the new program in place of this one and starts it.
    pub fn install(path: &std::path::Path) -> Option<bool> {
        let program = std::env::current_exe().ok()?;
        let old = replaced(&program);
        // A running program cannot be overwritten, but it can be renamed.
        std::fs::rename(&program, &old).ok()?;
        let started = std::fs::copy(path, &program).is_ok() && std::process::Command::new(&program).spawn().is_ok();
        if !started {
            let _ = std::fs::remove_file(&program);
            let _ = std::fs::rename(&old, &program);
            return None;
        }
        Some(true)
    }

    pub fn remove_replaced() {
        let Ok(old) = std::env::current_exe().map(|p| replaced(&p)) else { return };
        if old.exists() {
            // The previous version may still be closing.
            std::thread::spawn(move || {
                for _ in 0..20 {
                    if std::fs::remove_file(&old).is_ok() {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(500));
                }
            });
        }
    }

    /// Window icons for every theme, `THEMES` order: 16, 32 and 64 pixels.
    macro_rules! icons {
        ($($n:literal)*) => { [$(Icon {
            small: *include_bytes!(concat!("../assets/icon/", $n, "/16.rgba")),
            medium: *include_bytes!(concat!("../assets/icon/", $n, "/32.rgba")),
            big: *include_bytes!(concat!("../assets/icon/", $n, "/64.rgba")),
        }),*] };
    }
    static ICONS: [Icon; crate::draw::THEMES.len()] = icons!(0 1 2 3 4 5);

    /// The window opens with the icon of the saved theme.
    pub fn startup_icon() -> Option<Icon> {
        let theme = crate::settings::parse(&super::load(), "").settings.theme;
        Some(ICONS[theme].clone())
    }

    #[cfg(not(windows))]
    pub fn set_icon(_theme: usize) {}

    /// Changes the icon of the open window and its taskbar button.
    #[cfg(windows)]
    pub fn set_icon(theme: usize) {
        use std::ffi::c_void;
        #[link(name = "user32")]
        extern "system" {
            fn GetActiveWindow() -> *mut c_void;
            fn GetSystemMetrics(index: i32) -> i32;
            fn CreateIconFromResourceEx(bits: *const u8, size: u32, icon: i32, version: u32, w: i32, h: i32, flags: u32) -> *mut c_void;
            fn SendMessageW(window: *mut c_void, message: u32, w: usize, l: isize) -> isize;
        }
        const WM_SETICON: u32 = 0x80;
        const SM_CXICON: i32 = 11;
        const SM_CXSMICON: i32 = 49;
        let icon = &ICONS[theme];
        unsafe {
            let window = GetActiveWindow();
            if window.is_null() {
                return;
            }
            for (kind, metric) in [(0, SM_CXSMICON), (1, SM_CXICON)] {
                let (side, pixels): (usize, &[u8]) = match GetSystemMetrics(metric) {
                    ..=16 => (16, &icon.small),
                    17..=32 => (32, &icon.medium),
                    _ => (64, &icon.big),
                };
                let bits = icon_resource(side, pixels);
                let side = side as i32;
                let handle = CreateIconFromResourceEx(bits.as_ptr(), bits.len() as u32, 1, 0x30000, side, side, 0);
                if !handle.is_null() {
                    SendMessageW(window, WM_SETICON, kind, handle as isize);
                }
            }
        }
    }

    /// An icon as Windows stores it: header, BGRA rows bottom-up, empty mask.
    #[cfg(windows)]
    fn icon_resource(side: usize, rgba: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        for v in [40, side as u32, 2 * side as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
            out.extend(v.to_le_bytes());
        }
        for row in rgba.chunks(side * 4).rev() {
            out.extend(row.chunks(4).flat_map(|p| [p[2], p[1], p[0], p[3]]));
        }
        out.resize(out.len() + side.div_ceil(32) * 4 * side, 0);
        out
    }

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

pub use imp::{download, install, locale, set_icon, startup_icon, to_background, vibrate, CAN_UPDATE};

pub fn update_file(attempt: u32) -> Option<PathBuf> {
    let dir = imp::data_dir()?.join("update");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.join(format!("{attempt}.bin")))
}

/// Leftovers of the last update.
pub fn remove_old_updates() {
    if let Some(dir) = imp::data_dir() {
        let _ = std::fs::remove_dir_all(dir.join("update"));
    }
    imp::remove_replaced();
}

#[cfg(target_arch = "wasm32")]
pub use imp::{load, store};

#[cfg(not(target_arch = "wasm32"))]
fn save_path() -> Option<PathBuf> {
    imp::data_dir().map(|d| d.join("save.txt"))
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load() -> String {
    save_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default()
}

#[cfg(not(target_arch = "wasm32"))]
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
