//! `fluidbudgeting-cli`: run any core command against your encrypted vault from a terminal.
//!
//! ```text
//! fluidbudgeting-cli overview
//! fluidbudgeting-cli spending --arg from=2026-11-01 --arg to=2026-11-30
//! fluidbudgeting-cli export-csv > transactions.csv
//! fluidbudgeting-cli call '{"cmd":"move_vendor","vendor":"starbucks","category":"coffee"}'
//! fluidbudgeting-cli backup-verify backup.fbbackup
//! ```
//!
//! The vault is the desktop app's `vault.fbv` unless `--vault` or `FB_VAULT` says otherwise.
//! The passphrase is read from the terminal (or `FB_PASSPHRASE_FILE`), never from arguments.
//! Writes are saved atomically; close the desktop app first so the two don't race.

use fluidbudgeting_core::App;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const WRITES: &[&str] = &[
    "put",
    "patch",
    "delete",
    "move_vendor",
    "set_txn_category",
    "import",
    "resolve",
    "snapshot",
    "set_setting",
    "backup_restore",
    "change_passphrase",
    "set_decoy",
    "clear_decoy",
];

fn usage() -> ! {
    eprintln!(
        "usage: fluidbudgeting-cli [--vault PATH] <command> [--arg key=value ...]\n\
         \n\
         commands:\n  \
         status                 vault status (no passphrase needed)\n  \
         init [sample]          create a new vault (optionally with made-up sample data)\n  \
         overview | net_worth | spending | monthly | budgets | recurring | forecast | txns | vendors | settings | diagnostics\n  \
         export-json | export-csv\n  \
         import FILE --arg account=ID      import CSV, OFX, QFX or QIF\n  \
         backup FILE [--encrypt]           write an .fbbackup (asks for a backup passphrase with --encrypt)\n  \
         backup-verify FILE                check a backup opens (no vault needed)\n  \
         call JSON                         any core command, like '{{\"cmd\":\"overview\"}}'\n"
    );
    std::process::exit(2)
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn default_vault() -> PathBuf {
    if let Ok(p) = std::env::var("FB_VAULT") {
        return p.into();
    }
    let id = "io.github.lin8x.fluidbudgeting";
    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).unwrap_or_default();
    let base = if cfg!(target_os = "macos") {
        PathBuf::from(&home).join("Library/Application Support")
    } else if cfg!(windows) {
        std::env::var("APPDATA").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(&home))
    } else {
        std::env::var("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from(&home).join(".local/share"))
    };
    base.join(id).join("vault.fbv")
}

fn passphrase(prompt: &str) -> String {
    if let Ok(f) = std::env::var("FB_PASSPHRASE_FILE") {
        return std::fs::read_to_string(f).unwrap_or_default().lines().next().unwrap_or("").to_string();
    }
    rpassword::prompt_password(prompt).unwrap_or_else(|_| die("couldn't read the passphrase"))
}

fn die(m: &str) -> ! {
    eprintln!("error: {m}");
    std::process::exit(1)
}

fn write_atomic(p: &Path, data: &[u8]) {
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, data).and_then(|_| std::fs::rename(&tmp, p)).unwrap_or_else(|e| die(&format!("couldn't save: {e}")));
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut vault = default_vault();
    let mut kv = Map::new();
    let mut encrypt = false;
    let mut rest = vec![];
    while !args.is_empty() {
        let a = args.remove(0);
        match a.as_str() {
            "--vault" if !args.is_empty() => vault = args.remove(0).into(),
            "--arg" if !args.is_empty() => {
                let s = args.remove(0);
                let (k, v) = s.split_once('=').unwrap_or_else(|| usage());
                kv.insert(k.into(), serde_json::from_str(v).unwrap_or(json!(v)));
            }
            "--encrypt" => encrypt = true,
            "-h" | "--help" => usage(),
            _ => rest.push(a),
        }
    }
    let Some(cmd) = rest.first().cloned() else { usage() };

    if cmd == "backup-verify" {
        let f = rest.get(1).unwrap_or_else(|| usage());
        let b = std::fs::read(f).unwrap_or_else(|e| die(&e.to_string()));
        let pass = fluidbudgeting_core::backup::is_encrypted(&b).then(|| passphrase("Backup passphrase: "));
        println!("{}", serde_json::to_string_pretty(&fluidbudgeting_core::backup::verify(&b, pass.as_deref())).unwrap());
        return;
    }

    let bytes = std::fs::read(&vault).ok();
    let guard_path = vault.with_file_name("guard.json");
    let guard = std::fs::read_to_string(&guard_path).ok();
    let node = 0x00C1_1000_0000 | (now() & 0xFFFF_FFFF);
    let mut app = App::new(bytes.as_deref(), guard.as_deref(), node).unwrap_or_else(|e| die(&e));
    if cmd == "status" {
        println!("{}", serde_json::to_string_pretty(&app.status(now())).unwrap());
        return;
    }
    if cmd == "init" {
        if bytes.is_some() {
            die(&format!("a vault already exists at {}", vault.display()));
        }
        let p = passphrase("New passphrase: ");
        if std::env::var("FB_PASSPHRASE_FILE").is_err() && passphrase("Again: ") != p {
            die("the passphrases don't match");
        }
        app.create(&p, now(), rest.iter().any(|a| a == "sample")).unwrap_or_else(|e| die(&e));
        if let Some(parent) = vault.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        write_atomic(&vault, &app.take_vault_bytes().unwrap_or_default());
        eprintln!("created {}", vault.display());
        return;
    }
    if bytes.is_none() {
        die(&format!("no vault at {} (use --vault PATH)", vault.display()));
    }
    let res = app.unlock(&passphrase("Passphrase: "), now());
    let _ = std::fs::write(&guard_path, app.guard_json());
    res.unwrap_or_else(|e| die(&e));

    let request: Value = match cmd.as_str() {
        "call" => serde_json::from_str(rest.get(1).unwrap_or_else(|| usage())).unwrap_or_else(|e| die(&e.to_string())),
        "export-json" => json!({"cmd": "export_json"}),
        "export-csv" => json!({"cmd": "export_csv"}),
        "import" => {
            let f = rest.get(1).unwrap_or_else(|| usage());
            let mut m = kv.clone();
            m.insert("cmd".into(), json!("import"));
            m.insert("text".into(), json!(std::fs::read_to_string(f).unwrap_or_else(|e| die(&e.to_string()))));
            Value::Object(m)
        }
        "backup" => {
            let pass = encrypt.then(|| passphrase("New backup passphrase: "));
            json!({"cmd": "backup_create", "passphrase": pass})
        }
        other => {
            let mut m = kv.clone();
            m.insert("cmd".into(), json!(other.replace('-', "_")));
            Value::Object(m)
        }
    };
    let name = request["cmd"].as_str().unwrap_or("").to_string();
    let out = app.dispatch(&request, now());
    if let Some(e) = out.get("error").and_then(|e| e.as_str()) {
        die(e);
    }
    if WRITES.contains(&name.as_str()) {
        if let Some(v) = app.take_vault_bytes() {
            write_atomic(&vault, &v);
        }
    }
    match name.as_str() {
        "export_csv" => print!("{}", out["csv"].as_str().unwrap_or("")),
        "backup_create" => {
            let f = rest.get(1).unwrap_or_else(|| usage());
            let data = fluidbudgeting_core::unb64(out["data"].as_str().unwrap_or("")).unwrap_or_else(|e| die(&e));
            write_atomic(Path::new(f), &data);
            eprintln!("wrote {f}");
        }
        _ => println!("{}", serde_json::to_string_pretty(&out).unwrap()),
    }
}
