//! Thin WebAssembly wrapper around `fluidbudgeting_core::App` for the browser build.

use fluidbudgeting_core::App;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct FluidCore {
    app: App,
}

fn js_err(e: String) -> JsValue {
    JsValue::from_str(&e)
}

#[wasm_bindgen]
impl FluidCore {
    #[wasm_bindgen(constructor)]
    pub fn new(vault: Option<Vec<u8>>, guard: Option<String>, node: f64) -> Result<FluidCore, JsValue> {
        let app = App::new(vault.as_deref(), guard.as_deref(), node as u64).map_err(js_err)?;
        Ok(FluidCore { app })
    }

    pub fn status(&self, now: f64) -> String {
        serde_json_string(&self.app.status(now as u64))
    }

    pub fn create(&mut self, pass: &str, now: f64, sample: bool) -> Result<(), JsValue> {
        self.app.create(pass, now as u64, sample).map_err(js_err)
    }

    pub fn unlock(&mut self, pass: &str, now: f64) -> Result<(), JsValue> {
        self.app.unlock(pass, now as u64).map_err(js_err)
    }

    #[wasm_bindgen(js_name = unlockWithToken)]
    pub fn unlock_with_token(&mut self, token: &str, now: f64) -> Result<(), JsValue> {
        self.app.unlock_with_token(token, now as u64).map_err(js_err)
    }

    pub fn lock(&mut self) {
        self.app.lock();
    }

    pub fn call(&mut self, cmd: &str, now: f64) -> String {
        self.app.call(cmd, now as u64)
    }

    /// Encrypted vault bytes to persist, or undefined if nothing changed.
    #[wasm_bindgen(js_name = takeVault)]
    pub fn take_vault(&mut self) -> Option<Vec<u8>> {
        self.app.take_vault_bytes()
    }

    pub fn guard(&self) -> String {
        self.app.guard_json()
    }

    pub fn erase(&mut self) {
        self.app.erase();
    }
}

fn serde_json_string<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_string(v).unwrap_or_default()
}
