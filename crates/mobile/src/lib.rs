//! Android entry point. GameActivity loads `libnortheast_android.so`, and
//! `#[bevy_main]` turns `main` below into the `android_main` it calls.
//!
//! The game reads its data and fonts with plain file reads from a `data/` folder
//! and the `assets/` folder beside it. In an APK they are packed inside the
//! package, so the first start (and the first start after an update) copies them
//! into the app's own folder and points NORTHEAST_DATA there. Saves go beside
//! them, in `saves/`, as on a desktop.

use bevy::prelude::*;

#[bevy_main]
fn main() {
    #[cfg(target_os = "android")]
    {
        logcat::send_panics_there();
        unpack::files_from_apk();
    }
    northeast::run();
}

/// A phone has no console, so a panic would vanish: write it to logcat
/// (tag `northeast`), where `adb logcat` and the emulator check in CI see it.
#[cfg(target_os = "android")]
mod logcat {
    use std::ffi::{c_char, c_int, CString};

    #[link(name = "log")]
    extern "C" {
        fn __android_log_write(prio: c_int, tag: *const c_char, text: *const c_char) -> c_int;
    }

    const ERROR: c_int = 6;

    fn error(text: &str) {
        let tag = CString::new("northeast").unwrap();
        let text = CString::new(text.replace('\0', " ")).unwrap();
        // SAFETY: both are valid NUL-terminated strings that outlive the call.
        unsafe {
            __android_log_write(ERROR, tag.as_ptr(), text.as_ptr());
        }
    }

    pub fn send_panics_there() {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let at = info.location().map(|l| format!("{}:{}", l.file(), l.line())).unwrap_or_default();
            let payload = info.payload();
            let why = payload
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| payload.downcast_ref::<String>().cloned())
                .unwrap_or_default();
            error(&format!("panicked at {at}: {why}"));
            previous(info);
        }));
    }
}

#[cfg(target_os = "android")]
mod unpack {
    use std::{
        ffi::CString,
        fs,
        path::{Path, PathBuf},
    };

    /// Written by scripts/stage-apk-assets.sh: a build stamp, then one packed file a line.
    const LIST: &str = "northeast-files.txt";

    pub fn files_from_apk() {
        let app = bevy::android::ANDROID_APP.get().expect("GameActivity hands Bevy the app before main");
        let root: PathBuf = app.internal_data_path().expect("the app's own folder");
        let assets = app.asset_manager();
        let read = |name: &str| -> Option<Vec<u8>> {
            let c = CString::new(name).ok()?;
            let mut asset = assets.open(&c)?;
            asset.buffer().ok().map(|b| b.to_vec())
        };
        let list = read(LIST).expect("northeast-files.txt is packed in the APK");
        let list = String::from_utf8(list).expect("the file list is UTF-8");
        let mut lines = list.lines();
        let stamp = lines.next().unwrap_or_default().trim().to_string();
        let stamp_file = root.join("unpacked.txt");
        if fs::read_to_string(&stamp_file).ok().as_deref().map(str::trim) != Some(stamp.as_str()) {
            for rel in lines.map(str::trim).filter(|l| !l.is_empty()) {
                let bytes = read(rel).unwrap_or_else(|| panic!("{rel} is listed but not in the APK"));
                let dest = root.join(where_it_goes(rel));
                if let Some(dir) = dest.parent() {
                    fs::create_dir_all(dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display()));
                }
                fs::write(&dest, bytes).unwrap_or_else(|e| panic!("{}: {e}", dest.display()));
            }
            fs::write(&stamp_file, &stamp).unwrap_or_else(|e| panic!("{}: {e}", stamp_file.display()));
        }
        std::env::set_var("NORTHEAST_DATA", root.join("data"));
    }

    /// `data/...` keeps its path. Fonts and sounds sit at the APK's asset root,
    /// where Bevy's asset server reads them on Android; on disk they go under
    /// `assets/`, where the desktop layout has them.
    fn where_it_goes(rel: &str) -> PathBuf {
        if rel.starts_with("data/") {
            PathBuf::from(rel)
        } else {
            Path::new("assets").join(rel)
        }
    }
}
