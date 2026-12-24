//! Native helpers. On Android they call `NativePlugin.kt`; on desktop they're no-ops
//! (desktop installs are handled in the app crate).

use serde::{Deserialize, Serialize};
use tauri::plugin::{Builder, TauriPlugin};
use tauri::{Manager, Runtime};

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct Source {
    /// Package name of the store that installed the app (Play, F-Droid, Obtainium...), or empty.
    pub installer: String,
}

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct Value {
    #[serde(default)]
    pub value: String,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Path {
    pub path: String,
}

pub struct Native<R: Runtime>(#[allow(dead_code)] Handle<R>);

#[cfg(target_os = "android")]
type Handle<R> = tauri::plugin::PluginHandle<R>;
#[cfg(not(target_os = "android"))]
type Handle<R> = std::marker::PhantomData<fn() -> R>;

impl<R: Runtime> Native<R> {
    #[cfg(target_os = "android")]
    fn run<A: Serialize, T: serde::de::DeserializeOwned>(&self, m: &str, a: A) -> Result<T, String> {
        self.0.run_mobile_plugin(m, a).map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "android"))]
    fn run<A: Serialize, T: serde::de::DeserializeOwned + Default>(&self, _m: &str, _a: A) -> Result<T, String> {
        Ok(T::default())
    }
    pub fn install_source(&self) -> Result<Source, String> {
        self.run("installSource", ())
    }
    pub fn install_apk(&self, path: String) -> Result<Value, String> {
        self.run("installApk", Path { path })
    }
    pub fn keystore_put(&self, value: String) -> Result<Value, String> {
        self.run("keystorePut", Value { value })
    }
    pub fn keystore_get(&self) -> Result<Value, String> {
        self.run("keystoreGet", ())
    }
    pub fn keystore_clear(&self) -> Result<Value, String> {
        self.run("keystoreClear", ())
    }
    pub fn app_cert_sha256(&self) -> Result<Value, String> {
        self.run("appCertSha256", ())
    }
    pub fn set_secure(&self, on: bool) -> Result<Value, String> {
        self.run("setSecure", serde_json::json!({ "on": on }))
    }
    pub fn set_app_icon(&self, value: String) -> Result<Value, String> {
        self.run("setAppIcon", Value { value })
    }
}

pub trait NativeExt<R: Runtime> {
    fn native(&self) -> &Native<R>;
}
impl<R: Runtime, T: Manager<R>> NativeExt<R> for T {
    fn native(&self) -> &Native<R> {
        self.state::<Native<R>>().inner()
    }
}

#[tauri::command]
fn install_source<R: Runtime>(app: tauri::AppHandle<R>) -> Result<Source, String> {
    app.native().install_source()
}
#[tauri::command]
fn install_apk<R: Runtime>(app: tauri::AppHandle<R>, path: String) -> Result<Value, String> {
    app.native().install_apk(path)
}
#[tauri::command]
fn keystore_put<R: Runtime>(app: tauri::AppHandle<R>, value: String) -> Result<(), String> {
    app.native().keystore_put(value).map(|_| ())
}
#[tauri::command]
fn keystore_get<R: Runtime>(app: tauri::AppHandle<R>) -> Result<String, String> {
    app.native().keystore_get().map(|v| v.value)
}
#[tauri::command]
fn keystore_clear<R: Runtime>(app: tauri::AppHandle<R>) -> Result<(), String> {
    app.native().keystore_clear().map(|_| ())
}
#[tauri::command]
fn app_cert_sha256<R: Runtime>(app: tauri::AppHandle<R>) -> Result<String, String> {
    app.native().app_cert_sha256().map(|v| v.value)
}
#[tauri::command]
fn set_secure<R: Runtime>(app: tauri::AppHandle<R>, on: bool) -> Result<(), String> {
    app.native().set_secure(on).map(|_| ())
}
#[tauri::command]
fn set_app_icon<R: Runtime>(app: tauri::AppHandle<R>, name: String) -> Result<(), String> {
    app.native().set_app_icon(name).map(|_| ())
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("fbnative")
        .invoke_handler(tauri::generate_handler![
            install_source,
            install_apk,
            keystore_put,
            keystore_get,
            keystore_clear,
            app_cert_sha256,
            set_secure,
            set_app_icon
        ])
        .setup(|app, _api| {
            #[cfg(target_os = "android")]
            let h = _api.register_android_plugin("io.github.lin8x.fluidbudgeting.fbnative", "NativePlugin")?;
            #[cfg(not(target_os = "android"))]
            let h = std::marker::PhantomData;
            app.manage(Native::<R>(h));
            Ok(())
        })
        .build()
}
