//! The app icon chosen in Settings > Appearance. Windows and Linux change the window (and taskbar)
//! icon, macOS the Dock icon, all while the app is open. The pictures come from `scripts/icons.sh`.
//! Android switches launcher icons in the fbnative plugin instead.

macro_rules! icons {
    ($($name:literal),+ $(,)?) => {
        const ICONS: &[(&str, &[u8])] = &[$(($name, include_bytes!(concat!("../icons/app/", $name, ".png")))),+];
    };
}
icons!("default", "dark", "ocean", "minimal", "mint", "sunset", "grape", "rose");

fn picture(name: &str) -> Result<&'static [u8], String> {
    ICONS.iter().find(|(n, _)| *n == name).map(|(_, b)| *b).ok_or_else(|| "unknown icon".into())
}

#[cfg(not(target_os = "macos"))]
#[tauri::command]
pub fn set_app_icon(app: tauri::AppHandle, name: String) -> Result<(), String> {
    use tauri::Manager;
    let img = tauri::image::Image::from_bytes(picture(&name)?).map_err(|e| e.to_string())?;
    for w in app.webview_windows().values() {
        w.set_icon(img.clone()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(target_os = "macos")]
#[tauri::command]
pub fn set_app_icon(app: tauri::AppHandle, name: String) -> Result<(), String> {
    use objc2::{AnyThread, MainThreadMarker};
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;
    let png = picture(&name)?;
    let (tx, rx) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let done = (|| {
            let app = NSApplication::sharedApplication(MainThreadMarker::new()?);
            // No image means the icon from the app bundle.
            let img = if name == "default" { None } else { Some(NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(png))?) };
            // SAFETY: called on the main thread with a valid image or none.
            unsafe { app.setApplicationIconImage(img.as_deref()) };
            Some(())
        })();
        let _ = tx.send(done);
    })
    .map_err(|e| e.to_string())?;
    // Commands that aren't async run on the main thread, where the closure has already run.
    rx.recv().ok().flatten().ok_or_else(|| "the Dock icon could not be changed".into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_icon_is_a_square_picture() {
        for (name, _) in super::ICONS {
            let img = tauri::image::Image::from_bytes(super::picture(name).unwrap()).unwrap();
            assert_eq!((img.width(), img.height()), (256, 256), "{name}");
        }
        assert!(super::picture("../secret").is_err());
    }
}
