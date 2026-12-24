const COMMANDS: &[&str] = &["install_source", "install_apk", "keystore_put", "keystore_get", "keystore_clear", "app_cert_sha256", "set_secure", "set_app_icon"];

fn main() {
    tauri_plugin::Builder::new(COMMANDS).android_path("android").build();
}
