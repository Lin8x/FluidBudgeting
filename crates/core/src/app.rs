//! The app facade every platform talks to. It owns the vault and the lock state, and
//! exposes one JSON command interface (`call`) so the WebAssembly, UniFFI and Tauri
//! bindings stay a few lines each.
//!
//! Nothing is readable until `unlock` succeeds. `lock` drops the decrypted ledger and
//! the key from memory.

use crate::ledger::{new_id, Ledger};
use crate::model::*;
use crate::vault::{KdfParams, Unlocked, Vault};
use crate::{date, reports};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

/// Lock-screen state kept outside the vault (it must be readable while locked).
/// It holds no financial data.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Guard {
    pub fails: u32,
    pub wait_until_ms: u64,
    /// Erase the vault after this many wrong passphrases in a row (0 = never).
    pub wipe_after: u32,
    pub install_id: u64,
}

impl Guard {
    /// No delay for the first 4 attempts, then 30 s doubling up to 1 hour.
    pub fn delay_ms(fails: u32) -> u64 {
        if fails < 5 {
            0
        } else {
            (30_000u64 << (fails - 5).min(7)).min(3_600_000)
        }
    }
}

pub struct App {
    vault: Option<Vault>,
    unlocked: Option<Unlocked>,
    ledger: Option<Ledger>,
    /// This compartment is the decoy. Known only after unlocking, kept in the encrypted
    /// data, never on disk in the clear.
    pub guard: Guard,
    node: u64,
    dirty: bool,
    params: KdfParams,
}

#[derive(Serialize)]
pub struct Status {
    pub has_vault: bool,
    pub unlocked: bool,
    pub wait_ms: u64,
    pub fails: u32,
    pub version: &'static str,
}

fn err(e: impl std::fmt::Display) -> Value {
    json!({ "error": e.to_string() })
}

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(|x| x.as_str()).unwrap_or("")
}

impl App {
    pub fn new(vault_bytes: Option<&[u8]>, guard_json: Option<&str>, node: u64) -> Result<App, String> {
        let vault = match vault_bytes {
            Some(b) if !b.is_empty() => Some(Vault::from_bytes(b).map_err(|e| e.to_string())?),
            _ => None,
        };
        let mut guard: Guard = guard_json.and_then(|g| serde_json::from_str(g).ok()).unwrap_or_default();
        if guard.install_id == 0 {
            guard.install_id = u64::from_le_bytes(crate::vault::random());
        }
        Ok(App { vault, unlocked: None, ledger: None, guard, node, dirty: false, params: KdfParams::current() })
    }

    /// Faster key derivation, for tests.
    pub fn with_params(mut self, p: KdfParams) -> Self {
        self.params = p;
        self
    }

    pub fn status(&self, now_ms: u64) -> Status {
        Status {
            has_vault: self.vault.is_some(),
            unlocked: self.ledger.is_some(),
            wait_ms: self.guard.wait_until_ms.saturating_sub(now_ms),
            fails: self.guard.fails,
            version: crate::VERSION,
        }
    }

    pub fn guard_json(&self) -> String {
        serde_json::to_string(&self.guard).unwrap_or_default()
    }

    /// Create a new vault. `sample` fills it with demo data for trying the app.
    pub fn create(&mut self, pass: &str, now_ms: u64, sample: bool) -> Result<(), String> {
        if pass.chars().count() < 6 {
            return Err("Use at least 6 characters".into());
        }
        let mut ledger =
            if sample { crate::decoy::generate(self.node, now_ms, now_ms, crate::decoy::Profile::Modest) } else { Ledger::with_defaults(self.node, now_ms) };
        if sample {
            // So the app can say it's showing made-up numbers (never set on a decoy vault).
            ledger.set_setting(now_ms, "sample_data", json!(true));
            ledger.store.outbox.clear();
        }
        let data = serde_json::to_vec(&ledger).map_err(|e| e.to_string())?;
        let (v, u) = Vault::create(pass, &data, self.params);
        self.vault = Some(v);
        self.unlocked = Some(u);
        self.ledger = Some(ledger);
        self.dirty = true;
        Ok(())
    }

    pub fn unlock(&mut self, pass: &str, now_ms: u64) -> Result<(), String> {
        let v = self.vault.as_ref().ok_or("No vault yet")?;
        if now_ms < self.guard.wait_until_ms {
            return Err(format!("Too many tries. Wait {} seconds.", (self.guard.wait_until_ms - now_ms).div_ceil(1000)));
        }
        match v.unlock(pass) {
            Ok(mut u) => {
                // Older vaults and slots move to the current format while the passphrase is known.
                if self.vault.as_mut().is_some_and(|v| v.upgrade(&mut u, pass)) {
                    self.dirty = true;
                }
                self.open(u, now_ms)
            }
            Err(e) => {
                self.guard.fails += 1;
                self.guard.wait_until_ms = now_ms + Guard::delay_ms(self.guard.fails);
                if self.guard.wipe_after > 0 && self.guard.fails >= self.guard.wipe_after {
                    self.vault = None;
                    self.guard.fails = 0;
                    self.guard.wait_until_ms = 0;
                    self.dirty = true;
                    return Err("wiped".into());
                }
                Err(e.to_string())
            }
        }
    }

    /// Unlock with a key the platform kept in its keychain behind biometrics.
    pub fn unlock_with_token(&mut self, token: &str, now_ms: u64) -> Result<(), String> {
        self.open(token_unlocked(token)?, now_ms)
    }

    /// Token for biometric unlock. Platforms store it in the Keychain / Keystore with
    /// user-presence protection, and delete it when biometrics are turned off.
    ///
    /// Opens whatever the person chose for their fingerprint: the real budget, or the decoy.
    /// From inside the decoy it's always the decoy's own token.
    pub fn unlock_token(&self) -> Option<String> {
        let u = self.unlocked.as_ref()?;
        if self.ledger.as_ref()?.device.bio_opens_decoy == Some(true) {
            return self.decoy_unlocked().map(|d| token_of(&d));
        }
        Some(token_of(u))
    }

    /// The decoy compartment as known from the real one, checked against the vault.
    fn decoy_unlocked(&self) -> Option<Unlocked> {
        if self.is_decoy() {
            return None;
        }
        let d = token_unlocked(self.ledger.as_ref()?.device.decoy_token.as_deref()?).ok()?;
        (d.slot != self.unlocked.as_ref()?.slot && self.vault.as_ref()?.read(&d).is_ok()).then_some(d)
    }

    fn open(&mut self, u: Unlocked, now_ms: u64) -> Result<(), String> {
        let v = self.vault.as_ref().ok_or("No vault")?;
        let data = v.read(&u).map_err(|e| e.to_string())?;
        let mut l: Ledger = serde_json::from_slice(&data).map_err(|e| format!("Data is damaged: {e}"))?;
        l.store.node = self.node;
        l.store.clock.n = self.node;
        l.migrate(now_ms);
        // Keep decoys looking alive: shift their dates forward to today.
        if l.setting("_decoy").and_then(|v| v.as_bool()).unwrap_or(false) {
            let last = l.setting("_decoy_day").and_then(|v| v.as_str().map(String::from)).unwrap_or_default();
            let today = date::from_unix_ms(now_ms);
            if last != today && l.setting("_decoy_source").and_then(|v| v.as_str().map(String::from)).as_deref() == Some("real") {
                let days = date::parse(&today).zip(date::parse(&last)).map_or(0, |(a, b)| a - b);
                crate::decoy::shift_days(&mut l, now_ms, days);
                l.set_setting(now_ms, "_decoy_day", json!(today));
                l.store.outbox.clear();
                self.dirty = true;
            } else if last != today {
                let seed = l.setting("_decoy_seed").and_then(|v| v.as_u64()).unwrap_or(1);
                let mut fresh = crate::decoy::generate(self.node, now_ms, seed, crate::decoy::Profile::Modest);
                for k in ["_decoy", "_decoy_seed", "features", "profile"] {
                    if let Some(val) = l.setting(k) {
                        fresh.set_setting(now_ms, k, val);
                    }
                }
                fresh.set_setting(now_ms, "_decoy_day", json!(today));
                fresh.store.outbox.clear();
                l = fresh;
                self.dirty = true;
            }
        }
        // Standards pick budgets for you once, when you have income but no budgets yet.
        if crate::feature(&l, "auto_budgets") && l.setting("_auto_budgets_done").is_none() && l.list::<Budget>(BUDGET).is_empty() {
            let today = date::from_unix_ms(now_ms);
            if crate::advice::apply_standard_budgets(&mut l, now_ms, &today) > 0 {
                l.set_setting(now_ms, "_auto_budgets_done", json!(true));
                self.dirty = true;
            }
        }
        // Backups became encrypted by default. Anyone already backing up without a passphrase
        // keeps working, with encryption shown as off so they can turn it on.
        if l.setting("backup_unencrypted").is_none()
            && l.setting("backup_pass").and_then(|p| p.as_str().map(|p| p.is_empty())).unwrap_or(true)
            && l.setting("backup_targets").and_then(|t| t.as_array().map(|a| !a.is_empty())).unwrap_or(false)
        {
            l.set_setting(now_ms, "backup_unencrypted", json!(true));
            self.dirty = true;
        }
        // No decoy and the real slot is current: stop trying old-format slots.
        let real = !l.setting("_decoy").and_then(|v| v.as_bool()).unwrap_or(false);
        if real && !decoy_on(&l) && self.vault.as_mut().is_some_and(|v| v.drop_legacy(&u)) {
            self.dirty = true;
        }
        self.guard.fails = 0;
        self.guard.wait_until_ms = 0;
        self.unlocked = Some(u);
        self.ledger = Some(l);
        Ok(())
    }

    pub fn lock(&mut self) {
        self.ledger = None;
        self.unlocked = None;
    }

    pub fn is_unlocked(&self) -> bool {
        self.ledger.is_some()
    }

    /// Bytes to persist, if anything changed since the last call.
    pub fn take_vault_bytes(&mut self) -> Option<Vec<u8>> {
        if !self.dirty {
            return None;
        }
        self.dirty = false;
        if let (Some(v), Some(u), Some(l)) = (self.vault.as_mut(), self.unlocked.as_ref(), self.ledger.as_ref()) {
            v.write(u, &serde_json::to_vec(l).ok()?);
        }
        Some(self.vault.as_ref().map(|v| v.to_bytes()).unwrap_or_default())
    }

    pub fn ledger(&self) -> Option<&Ledger> {
        self.ledger.as_ref()
    }

    pub fn ledger_mut(&mut self) -> Option<&mut Ledger> {
        self.dirty = true;
        self.ledger.as_mut()
    }

    fn is_decoy(&self) -> bool {
        self.ledger.as_ref().and_then(|l| l.setting("_decoy")).and_then(|v| v.as_bool()).unwrap_or(false)
    }

    /// The single JSON command interface. `cmd` is `{"cmd": "...", ...args}`.
    pub fn call(&mut self, cmd: &str, now_ms: u64) -> String {
        let v: Value = match serde_json::from_str(cmd) {
            Ok(v) => v,
            Err(e) => return err(e).to_string(),
        };
        self.dispatch(&v, now_ms).to_string()
    }

    pub fn dispatch(&mut self, v: &Value, now: u64) -> Value {
        let name = s(v, "cmd");
        let today = v.get("today").and_then(|t| t.as_str()).map(String::from).unwrap_or_else(|| date::from_unix_ms(now));
        // Works while locked too: the lock screen rates a new passphrase as you type.
        if name == "pass_strength" {
            return json!(crate::crypto::strength(s(v, "pass")));
        }
        if self.ledger.is_none() {
            return err("Locked");
        }
        // Commands that only read.
        {
            let l = self.ledger.as_ref().unwrap();
            let r = match name {
                "list" => Some(json!(l
                    .store
                    .list_json(s(v, "kind"))
                    .into_iter()
                    .filter(|x| s(v, "kind") != SETTING
                        || !matches!(x["id"].as_str(), Some(id) if id.starts_with('_') || id == "sync_key" || id == "simplefin_access"))
                    .collect::<Vec<_>>())),
                "overview" => Some(overview(l, &today)),
                "dashboard" => {
                    let mut d = crate::advice::dashboard(l, &today);
                    d["insights"] = json!(reports::insights(l, &today));
                    d["conflicts"] = json!(l.store.conflicts.len());
                    Some(d)
                }
                "places" => Some(crate::moving::places()),
                "onboarding_preview" => {
                    let p: crate::econ::Profile = serde_json::from_value(v.get("profile").cloned().unwrap_or_default()).unwrap_or_default();
                    Some(crate::econ::onboarding_preview(l, &p))
                }
                "invest" => {
                    let ids: Vec<String> = v.get("accounts").and_then(|x| serde_json::from_value(x.clone()).ok()).unwrap_or_default();
                    let mut a = crate::invest::analyze(l, &today, &ids);
                    if crate::feature(l, "invest_ideas") {
                        a["ideas"] = crate::invest::ideas(l, &today, &ids)["ideas"].clone();
                    }
                    Some(a)
                }
                "portfolio_plan" => {
                    Some(crate::invest::plan(l, &today, v.get("risk").and_then(|x| x.as_str()), v.get("horizon").and_then(|x| x.as_u64()).map(|x| x as u32)))
                }
                "news_requests" => Some(if crate::feature(l, "market_news") { json!(crate::invest::news_requests(l)) } else { json!([]) }),
                "news_digest" => Some(crate::invest::news_digest(&today, v.get("feeds").and_then(|x| x.as_array()).map(|x| x.as_slice()).unwrap_or(&[]))),
                "moving" => Some(crate::moving::compare(
                    l,
                    &today,
                    v.get("from").and_then(|x| x.as_str()).filter(|x| !x.is_empty()),
                    v.get("to").and_then(|x| x.as_str()).unwrap_or(""),
                    v.get("salary").and_then(|x| x.as_i64()),
                    v.get("pay").and_then(|x| x.as_str()).unwrap_or("same"),
                )),
                "transfers" => Some(crate::transfers::plan(l, &today, v)),
                "economy" => Some(crate::advice::economy(l, &today, v.get("salary").and_then(|x| x.as_i64()))),
                "goals" => Some(json!(crate::goals::all(l, &today))),
                "compare" => Some(crate::goals::compare(l, &today, v.get("period").and_then(|x| x.as_str()).unwrap_or("month"))),
                "stats" => Some(crate::goals::stats(l, &today)),
                "brief" => Some(crate::brief::brief(l, &today, v.get("period").and_then(|x| x.as_str()).unwrap_or("month"))),
                "ask" => Some(crate::ask::ask(l, &today, s(v, "q"))),
                "snaptrade_sign" => {
                    let id = l.setting("snaptrade_client_id").and_then(|x| x.as_str().map(String::from)).unwrap_or_default();
                    let key = l.setting("snaptrade_consumer_key").and_then(|x| x.as_str().map(String::from)).unwrap_or_default();
                    Some(match crate::snaptrade::sign(&id, &key, s(v, "method"), s(v, "path"), v.get("body").filter(|b| !b.is_null()), now / 1000) {
                        Ok(r) => {
                            json!({"method": r.method, "url": r.url, "headers": {"Signature": r.signature, "content-type": "application/json"}, "body": r.body})
                        }
                        Err(e) => err(e),
                    })
                }
                "pace" => Some(crate::goals::pace(l, &today, v.get("period").and_then(|x| x.as_str()).unwrap_or("month"))),
                "features" => {
                    Some(json!(crate::FEATURES.iter().map(|(k, label)| json!({"id": k, "label": label, "on": crate::feature(l, k)})).collect::<Vec<_>>()))
                }
                "debts" => Some(json!(crate::advice::debts(l, v.get("extra").and_then(|x| x.as_i64()).unwrap_or(0)))),
                "survivability" => Some(crate::econ::survivability(l, &crate::econ::profile(l), v.get("salary").and_then(|x| x.as_i64()).unwrap_or(0))),
                "decoy_vendors" => Some(json!({"vendors": vendors(l), "excluded": l.setting("decoy_exclude").unwrap_or(json!([]))})),
                "net_worth" => Some({
                    let mut nw = json!(reports::net_worth(l, &today));
                    let rate = crate::mix::tax_rate(l, &today);
                    nw["tax_rate"] = json!(rate);
                    nw["after_tax"] = json!(nw["net"].as_i64().unwrap_or(0) - (nw["pre_tax"].as_i64().unwrap_or(0) as f64 * rate / 100.0).round() as i64);
                    nw
                }),
                "account_types" => Some(crate::acct_types::catalog()),
                "account_mix" => Some(crate::mix::mix(l, &today)),
                "account_guesses" => Some(json!(crate::mix::guesses(l, &today))),
                "spending" => Some(json!(reports::spending(l, s(v, "from"), s(v, "to"), v.get("top").and_then(|x| x.as_u64()).unwrap_or(10) as usize))),
                "monthly" => Some(json!(reports::monthly(l, &today, v.get("n").and_then(|x| x.as_i64()).unwrap_or(12) as i32))),
                "budgets" => Some(json!(reports::budgets(l, v.get("month").and_then(|m| m.as_str()).unwrap_or(date::month_of(&today)), &today))),
                "recurring" => Some(json!(reports::recurring(l, &today))),
                "forecast" => Some(json!(reports::forecast(l, &today, v.get("years").and_then(|x| x.as_i64()).unwrap_or(30) as i32))),
                "txns" => Some(txns(l, v)),
                "vendors" => Some(vendors(l)),
                "conflicts" => Some(json!(l.store.conflicts.values().collect::<Vec<_>>())),
                "price_requests" => Some(json!(crate::prices::requests(l))),
                "simplefin_request" => Some(match l.setting("simplefin_access").and_then(|a| a.as_str().map(String::from)) {
                    None => err("SimpleFIN isn't connected"),
                    Some(a) => {
                        let since = l.setting("simplefin_last").and_then(|x| x.as_i64()).map(|t| t - 5 * 86_400).unwrap_or((now / 1000) as i64 - 90 * 86_400);
                        match crate::simplefin::accounts_request(&a, since) {
                            Ok(r) => json!({"url": r.url, "auth": r.auth}),
                            Err(e) => err(e),
                        }
                    }
                }),
                "simplefin_claim_url" => Some(match crate::simplefin::claim_url(s(v, "token")) {
                    Ok(u) => json!({"url": u}),
                    Err(e) => err(e),
                }),
                "export_json" => Some(json!({
                    "format": "fluidbudgeting-export", "version": 1, "exported": today,
                    "accounts": l.store.list_json(ACCOUNT), "transactions": l.store.list_json(TXN),
                    "categories": l.store.list_json(CATEGORY), "rules": l.store.list_json(RULE),
                    "budgets": l.store.list_json(BUDGET), "holdings": l.store.list_json(HOLDING),
                    "links": l.store.list_json(LINK), "net_worth_history": l.store.list_json(SNAPSHOT),
                })),
                "export_csv" => Some(json!({"csv": export_csv(l)})),
                "backup_create" => Some({
                    // Encrypted by default: the passphrase given, else the saved backup passphrase.
                    // Plain backups only when encryption was turned off in Settings.
                    let saved = l.setting("backup_pass").and_then(|p| p.as_str().map(String::from)).filter(|p| !p.is_empty());
                    let pass = v.get("passphrase").and_then(|p| p.as_str()).filter(|p| !p.is_empty()).map(String::from).or(saved);
                    let plain_ok = l.setting("backup_unencrypted").and_then(|x| x.as_bool()).unwrap_or(false);
                    match pass {
                        Some(p) => json!({"data": crate::b64(&crate::backup::create(l, &today, Some(&p))), "encrypted": true}),
                        None if plain_ok => json!({"data": crate::b64(&crate::backup::create(l, &today, None)), "encrypted": false}),
                        None => err("Backups are encrypted. Set a backup passphrase in Settings → Backups (or turn encryption off there)."),
                    }
                }),
                "backup_verify" => Some(match crate::unb64(s(v, "data")) {
                    Ok(b) => json!(crate::backup::verify(&b, v.get("passphrase").and_then(|p| p.as_str()))),
                    Err(e) => err(e),
                }),
                "settings" => Some(settings(l)),
                // `can_bio`: fingerprint can be tied to the decoy. False for a decoy set by an older
                // version until its passcode is set again, which is when its key becomes known.
                "decoy_status" => {
                    let d = &l.device;
                    Some(
                        json!({"enabled": decoy_on(l), "can_bio": self.decoy_unlocked().is_some(), "bio_opens": if d.bio_opens_decoy == Some(true) { "decoy" } else { "real" }, "bio_chosen": d.bio_opens_decoy.is_some()}),
                    )
                }
                // Whether to offer fingerprint unlock after a passphrase. Never in the decoy:
                // accepting would leave the fingerprint opening made-up numbers from then on.
                "bio_offer" => Some(json!({"offer": !self.is_decoy()})),
                "unlock_token" => Some(json!({"token": self.unlock_token()})),
                "sync_link_code" => Some(match (l.setting("sync_server"), l.setting("sync_key")) {
                    (Some(srv), Some(k)) => {
                        let key: Option<[u8; 32]> = crate::unb64(k.as_str().unwrap_or("")).ok().and_then(|k| k.try_into().ok());
                        match key {
                            Some(key) => json!({"code": crate::sync::link_code(srv.as_str().unwrap_or(""), &key)}),
                            None => err("Sync key is damaged"),
                        }
                    }
                    _ => err("Sync isn't set up"),
                }),
                "sync_push" => Some(match sync_key(l) {
                    None => err("Sync isn't set up"),
                    Some(key) => {
                        let ops = &l.store.outbox;
                        if ops.is_empty() {
                            json!({"batches": []})
                        } else {
                            let id = format!("{}-{}", l.store.node, ops.last().map(|o| o.id.clone()).unwrap_or_default());
                            json!({"batches": [{"id": id, "data": crate::b64(&crate::sync::seal_batch(&key, ops))}], "ops": ops.iter().map(|o| o.id.clone()).collect::<Vec<_>>()})
                        }
                    }
                }),
                "sync_cursor" => Some(json!({"cursor": l.store.cursor})),
                "diagnostics" => Some(json!({
                    "version": crate::VERSION, "schema": l.schema,
                    "accounts": l.store.live(ACCOUNT).count(), "transactions": l.store.live(TXN).count(),
                    "outbox": l.store.outbox.len(), "conflicts": l.store.conflicts.len(),
                    "sync": l.setting("sync_server").is_some(), "simplefin": l.setting("simplefin_access").is_some(),
                })),
                _ => None,
            };
            if let Some(r) = r {
                return r;
            }
        }
        let decoy = self.is_decoy();
        self.dirty = true;
        let l = self.ledger.as_mut().unwrap();
        match name {
            "put" => {
                let kind = s(v, "kind").to_string();
                let mut val = v.get("value").cloned().unwrap_or(json!({}));
                let id = val.get("id").and_then(|i| i.as_str()).filter(|i| !i.is_empty()).map(String::from).unwrap_or_else(new_id);
                if kind == TXN {
                    // Keep the vendor key in step with the payee.
                    if let Some(p) = val.get("payee").and_then(|p| p.as_str()) {
                        if val.get("vendor").is_none_or(|x| x.as_str() == Some("")) {
                            val["vendor"] = json!(crate::categorize::vendor_key(p));
                        }
                    }
                }
                if kind == ACCOUNT {
                    // The exact type decides the broad kind the rest of the core uses.
                    if let Some(k) = val.get("subtype").and_then(|t| t.as_str()).and_then(crate::acct_types::kind_of) {
                        val["kind"] = json!(k);
                    }
                }
                let mut m = val.as_object().cloned().unwrap_or_default();
                m.remove("id");
                if l.store.get(&kind, &id).is_none() && m.is_empty() {
                    m.insert("_".into(), json!(true));
                }
                l.patch(now, &kind, &id, &m);
                json!({"id": id})
            }
            "patch" => {
                let m = v.get("patch").and_then(|p| p.as_object()).cloned().unwrap_or_default();
                l.patch(now, s(v, "kind"), s(v, "id"), &m);
                json!({"ok": true})
            }
            "delete" => {
                l.delete(now, s(v, "kind"), s(v, "id"));
                json!({"ok": true})
            }
            "move_vendor" => {
                l.move_vendor(now, s(v, "vendor"), s(v, "category"));
                json!({"ok": true})
            }
            "recategorize" => {
                let reset = v.get("reset").and_then(|b| b.as_bool()).unwrap_or(false);
                let apply = v.get("apply").and_then(|b| b.as_bool()).unwrap_or(false);
                json!(l.recategorize(now, reset, apply))
            }
            "set_txn_category" => {
                let mut m = Map::new();
                m.insert("category".into(), json!(s(v, "category")));
                l.patch(now, TXN, s(v, "id"), &m);
                json!({"ok": true})
            }
            "import" => {
                let opts: crate::import::ImportOptions = v.get("options").cloned().and_then(|o| serde_json::from_value(o).ok()).unwrap_or_default();
                match crate::import::parse_any(s(v, "text"), &opts) {
                    Ok(rows) => {
                        let added = l.import(now, s(v, "account"), &rows);
                        json!({"added": added, "total": rows.len()})
                    }
                    Err(e) => err(e),
                }
            }
            "resolve" => {
                l.store.resolve(now, s(v, "id"), v.get("take_other").and_then(|b| b.as_bool()).unwrap_or(false));
                json!({"ok": true})
            }
            "simplefin_connect" => {
                let access = s(v, "access_url").trim().to_string();
                if !access.starts_with("https://") || !access.contains('@') {
                    return err("SimpleFIN returned an unexpected access URL");
                }
                l.set_setting(now, "simplefin_access", json!(access));
                json!({"ok": true})
            }
            "snaptrade_connect" => {
                let (id, key) = (s(v, "client_id").trim().to_string(), s(v, "consumer_key").trim().to_string());
                if id.len() < 4 || key.len() < 8 {
                    return err("Paste both the client ID and the consumer key from your SnapTrade Personal key");
                }
                l.set_setting(now, "snaptrade_client_id", json!(id));
                l.set_setting(now, "snaptrade_consumer_key", json!(key));
                json!({"ok": true})
            }
            "snaptrade_disconnect" => {
                l.set_setting(now, "snaptrade_client_id", Value::Null);
                l.set_setting(now, "snaptrade_consumer_key", Value::Null);
                json!({"ok": true})
            }
            "snaptrade_apply" => {
                let empty = serde_json::Map::new();
                match crate::snaptrade::apply(l, now, s(v, "accounts"), v.get("holdings").and_then(|h| h.as_object()).unwrap_or(&empty)) {
                    Ok(r) => {
                        l.set_setting(now, "brokers_synced_at", json!(now));
                        l.snapshot(now);
                        json!(r)
                    }
                    Err(e) => err(e),
                }
            }
            "simplefin_disconnect" => {
                l.set_setting(now, "simplefin_access", Value::Null);
                json!({"ok": true})
            }
            "simplefin_apply" => match crate::simplefin::apply(l, now, s(v, "body")) {
                Ok(r) => {
                    l.set_setting(now, "simplefin_last", json!(now / 1000));
                    l.snapshot(now);
                    json!(r)
                }
                Err(e) => err(e),
            },
            "price_apply" => {
                let q = crate::prices::parse(s(v, "provider"), s(v, "body"));
                let n = crate::prices::apply(l, now, &q);
                l.snapshot(now);
                json!({"updated": n})
            }
            "snapshot" => {
                l.snapshot(now);
                json!({"ok": true})
            }
            "apply_standards" => json!({"added": crate::advice::apply_standard_budgets(l, now, &today)}),
            "dismiss_tip" => {
                let mut d: Vec<String> = l.setting("dismissed_tips").and_then(|x| serde_json::from_value(x).ok()).unwrap_or_default();
                let id = s(v, "id").to_string();
                if !d.contains(&id) {
                    d.push(id);
                }
                l.set_setting(now, "dismissed_tips", json!(d));
                json!({"ok": true})
            }
            "set_feature" => {
                let mut f = l.setting("features").filter(|x| x.is_object()).unwrap_or(json!({}));
                f[s(v, "id")] = json!(v.get("on").and_then(|x| x.as_bool()).unwrap_or(true));
                l.set_setting(now, "features", f);
                json!({"ok": true})
            }
            "set_random" => {
                // "yes", "no" or "" (automatic) for one transaction.
                let mut m = serde_json::Map::new();
                m.insert("random".into(), json!(s(v, "value")));
                l.patch(now, TXN, s(v, "id"), &m);
                json!({"ok": true})
            }
            "set_setting" => {
                let k = s(v, "key");
                if k.starts_with('_') || k == "sync_key" || k == "simplefin_access" {
                    return err("That setting can't be changed directly");
                }
                l.set_setting(now, k, v.get("value").cloned().unwrap_or(Value::Null));
                json!({"ok": true})
            }
            "sync_setup" => {
                // Either join with a link code, or start a new household on a server.
                let (server, key) = match v.get("code").and_then(|c| c.as_str()) {
                    Some(code) => match crate::sync::parse_link_code(code) {
                        Ok(x) => x,
                        Err(e) => return err(e),
                    },
                    None => (s(v, "server").trim_end_matches('/').to_string(), crate::vault::random()),
                };
                if !server.starts_with("https://") && !server.starts_with("http://localhost") && !server.starts_with("http://127.0.0.1") {
                    return err("Use an https:// server address");
                }
                l.set_setting(now, "sync_server", json!(server));
                l.set_setting(now, "sync_key", json!(crate::b64(&key)));
                // The first push must carry everything this device has.
                let snapshot = l.store.snapshot_ops();
                let pending: std::collections::HashSet<String> = l.store.outbox.iter().map(|o| o.id.clone()).collect();
                l.store.outbox.extend(snapshot.into_iter().filter(|o| !pending.contains(&o.id)));
                json!({"ok": true})
            }
            "sync_ack" => {
                let ids: Vec<String> = v.get("ops").and_then(|o| serde_json::from_value(o.clone()).ok()).unwrap_or_default();
                l.store.ack(&ids);
                json!({"ok": true})
            }
            "sync_pull_apply" => {
                let Some(key) = sync_key(l) else { return err("Sync isn't set up") };
                let mut applied = 0;
                let mut bad = 0;
                for b in v.get("batches").and_then(|b| b.as_array()).cloned().unwrap_or_default() {
                    match crate::unb64(s(&b, "data")).and_then(|d| crate::sync::open_batch(&key, &d)) {
                        Ok(mut ops) => {
                            ops.retain(|o| o.kind != SETTING || !is_decoy_mark(&o.entity));
                            applied += ops.len();
                            l.store.apply_remote(&ops, now);
                        }
                        Err(_) => bad += 1,
                    }
                }
                if let Some(c) = v.get("cursor").and_then(|c| c.as_u64()) {
                    l.store.cursor = l.store.cursor.max(c);
                }
                json!({"applied": applied, "unreadable": bad, "conflicts": l.store.conflicts.len()})
            }
            "backup_restore" => {
                let b = match crate::unb64(s(v, "data")) {
                    Ok(b) => b,
                    Err(e) => return err(e),
                };
                match crate::backup::open(&b, v.get("passphrase").and_then(|p| p.as_str())) {
                    Ok(a) => {
                        let keep: Vec<(String, Value)> =
                            ["_decoy", "_decoy_seed", "_decoy_source", "_decoy_day"].iter().filter_map(|k| l.setting(k).map(|x| (k.to_string(), x))).collect();
                        let mut fresh = crate::backup::restore_archive(&a, l.store.node);
                        // A backup made inside a decoy must not mark the real budget as one: it
                        // would be replaced with made-up numbers the next day.
                        if let Some(m) = fresh.store.entities.get_mut(SETTING) {
                            m.retain(|id, _| !is_decoy_mark(id));
                        }
                        // The backup may come from another device; this vault's decoy stays as it is.
                        fresh.device = l.device.clone();
                        fresh.device.decoy_on = Some(decoy_on(l));
                        for (k, x) in keep {
                            fresh.set_setting(now, &k, x);
                        }
                        *l = fresh;
                        json!({"ok": true})
                    }
                    Err(e) => err(e),
                }
            }
            "change_passphrase" => {
                let (Some(vault), Some(u)) = (self.vault.as_mut(), self.unlocked.as_ref()) else { return err("Locked") };
                match vault.unlock(s(v, "old")) {
                    Ok(chk) if chk.slot == u.slot => {}
                    _ => return err("Current passphrase is wrong"),
                }
                if s(v, "new").chars().count() < 6 {
                    return err("Use at least 6 characters");
                }
                vault.rekey(u, s(v, "new"));
                json!({"ok": true})
            }
            "set_decoy" => {
                let pass = s(v, "pass");
                if pass.chars().count() < 4 {
                    return err("Use at least 4 characters");
                }
                if decoy {
                    // Inside the decoy, pretend it worked and never touch the real data.
                    l.device.decoy_on = Some(true);
                    return json!({"ok": true});
                }
                let seed = u64::from_le_bytes(crate::vault::random());
                let exclude: Vec<String> = v.get("exclude").and_then(|x| serde_json::from_value(x.clone()).ok()).unwrap_or_default();
                let from_real = s(v, "source") != "generated";
                l.set_setting(now, "decoy_exclude", json!(exclude));
                l.set_setting(now, "decoy_source", json!(if from_real { "real" } else { "generated" }));
                let mut d = if from_real {
                    crate::decoy::from_real(l, self.node, now, seed, &exclude)
                } else {
                    crate::decoy::generate(self.node, now, seed, crate::decoy::Profile::Modest)
                };
                d.set_setting(now, "_decoy_source", json!(if from_real { "real" } else { "generated" }));
                // Keep the toggles the same so the decoy looks like your app.
                if let Some(f) = l.setting("features") {
                    d.set_setting(now, "features", f);
                }
                d.set_setting(now, "_decoy", json!(true));
                d.set_setting(now, "_decoy_seed", json!(seed));
                d.set_setting(now, "_decoy_day", json!(today));
                d.store.outbox.clear();
                let data = serde_json::to_vec(&d).unwrap_or_default();
                let real_bytes = serde_json::to_vec(&*l).unwrap_or_default();
                let current = self.decoy_unlocked();
                let (Some(vault), Some(u)) = (self.vault.as_mut(), self.unlocked.as_ref()) else { return err("Locked") };
                vault.write(u, &real_bytes);
                match vault.set_decoy(u, pass, &data, current.as_ref()) {
                    Ok(d) => {
                        let dev = &mut self.ledger.as_mut().unwrap().device;
                        dev.decoy_on = Some(true);
                        dev.decoy_token = Some(token_of(&d));
                        json!({"ok": true})
                    }
                    Err(_) => err("Choose a decoy passcode that's different from your real one"),
                }
            }
            "clear_decoy" => {
                // Fingerprint unlock that opened the decoy has nothing left to open: the app
                // must set it up again (or turn it off).
                let bio_reset = l.device.bio_opens_decoy == Some(true);
                l.device = crate::ledger::DeviceState { decoy_on: Some(false), ..Default::default() };
                if !decoy {
                    if let (Some(vault), Some(u)) = (self.vault.as_mut(), self.unlocked.as_ref()) {
                        vault.clear_decoy(u);
                    }
                }
                json!({"ok": true, "bio_reset": bio_reset})
            }
            // What fingerprint unlock opens: `opens` is "real" or "decoy". Returns the token to
            // protect with biometrics, replacing the stored one.
            "set_bio_opens" => {
                let to_decoy = s(v, "opens") == "decoy";
                if to_decoy && !decoy && self.decoy_unlocked().is_none() {
                    return err("Set the decoy passcode first");
                }
                self.ledger.as_mut().unwrap().device.bio_opens_decoy = Some(to_decoy && !decoy);
                json!({"token": self.unlock_token()})
            }
            "set_wipe_after" => {
                let n = v.get("n").and_then(|n| n.as_u64()).unwrap_or(0) as u32;
                self.guard.wipe_after = if n == 0 { 0 } else { n.max(5) };
                json!({"ok": true})
            }
            _ => err(format!("Unknown command: {name}")),
        }
    }

    /// Erase everything on this device.
    pub fn erase(&mut self) {
        self.lock();
        self.vault = None;
        self.guard = Guard { install_id: self.guard.install_id, ..Default::default() };
        self.dirty = true;
    }
}

fn token_of(u: &Unlocked) -> String {
    let mut b = vec![u.slot as u8];
    b.extend_from_slice(&u.key);
    crate::b64(&b)
}

fn token_unlocked(token: &str) -> Result<Unlocked, String> {
    let b = crate::unb64(token)?;
    if b.len() != 33 {
        return Err("Invalid unlock token".into());
    }
    Ok(Unlocked { slot: b[0] as usize & 1, key: b[1..].try_into().unwrap(), legacy: false })
}

/// Settings that describe one device's decoy. They never come in from sync or a backup.
fn is_decoy_mark(id: &str) -> bool {
    id == "decoy_enabled" || id == "_decoy" || id.starts_with("_decoy_")
}

/// Whether this device's vault has a decoy.
fn decoy_on(l: &Ledger) -> bool {
    l.device.decoy_on.unwrap_or_else(|| l.setting("decoy_enabled").and_then(|v| v.as_bool()).unwrap_or(false))
}

fn sync_key(l: &Ledger) -> Option<[u8; 32]> {
    crate::unb64(l.setting("sync_key")?.as_str()?).ok()?.try_into().ok()
}

fn settings(l: &Ledger) -> Value {
    let mut m = Map::new();
    for (id, e) in l.store.live(SETTING) {
        if id.starts_with('_') || matches!(id.as_str(), "sync_key" | "simplefin_access" | "snaptrade_client_id" | "snaptrade_consumer_key") {
            continue;
        }
        if let Some(f) = e.fields.get("value") {
            m.insert(id.clone(), f.value.clone());
        }
    }
    m.insert("simplefin_connected".into(), json!(l.setting("simplefin_access").is_some_and(|v| !v.is_null())));
    m.insert("snaptrade_connected".into(), json!(l.setting("snaptrade_consumer_key").is_some_and(|v| !v.is_null())));
    m.insert("currency".into(), json!(l.base_currency()));
    // Spell out the features that are off by default, so hosts can treat a missing key as "on".
    let f = m.entry("features").or_insert_with(|| json!({}));
    if let Some(f) = f.as_object_mut() {
        for k in crate::OFF_BY_DEFAULT {
            f.entry(k.to_string()).or_insert(json!(false));
        }
    }
    Value::Object(m)
}

fn overview(l: &Ledger, today: &str) -> Value {
    let month = date::month_of(today);
    let first = format!("{month}-01");
    let prev_first = date::add_months(&first, -1);
    let prev_same_day = date::add_months(today, -1);
    let this = reports::spending(l, &first, today, 8);
    let prev = reports::spending(l, &prev_first, &prev_same_day, 0);
    let history: Vec<Snapshot> = {
        let mut h: Vec<Snapshot> = l.list(SNAPSHOT);
        h.sort_by(|a, b| a.id.cmp(&b.id));
        h
    };
    json!({
        "today": today,
        "net_worth": reports::net_worth(l, today),
        "month": this,
        "prev_to_date_spent": prev.spent,
        "budgets": reports::budgets(l, month, today),
        "insights": reports::insights(l, today),
        "recurring": reports::recurring(l, today),
        "history": history,
        "monthly": reports::monthly(l, today, 6),
        "conflicts": l.store.conflicts.len(),
        "currency": l.base_currency(),
    })
}

fn txns(l: &Ledger, v: &Value) -> Value {
    let rules = l.rules();
    let from = v.get("from").and_then(|x| x.as_str()).unwrap_or("");
    let to = v.get("to").and_then(|x| x.as_str()).unwrap_or("9999");
    let acc = s(v, "account");
    let cat = s(v, "category");
    let vendor = s(v, "vendor");
    let q = s(v, "q").to_lowercase();
    let limit = v.get("limit").and_then(|x| x.as_u64()).unwrap_or(200) as usize;
    let offset = v.get("offset").and_then(|x| x.as_u64()).unwrap_or(0) as usize;
    let randoms = reports::random_ids(l);
    let only_random = v.get("random").and_then(|x| x.as_bool()).unwrap_or(false);
    let mut out: Vec<reports::TxnView> = l
        .list::<Txn>(TXN)
        .into_iter()
        .filter(|t| t.date.as_str() >= from && t.date.as_str() <= to)
        .filter(|t| acc.is_empty() || t.account == acc)
        .filter(|t| vendor.is_empty() || t.vendor == vendor)
        .filter(|t| q.is_empty() || t.payee.to_lowercase().contains(&q) || t.memo.to_lowercase().contains(&q) || t.vendor.contains(&q))
        .map(|t| reports::TxnView {
            category_final: l.category_of(&t, &rules),
            vendor_name: crate::categorize::display_name(&t.vendor),
            is_random: randoms.contains(&t.id),
            txn: t,
        })
        .filter(|t| cat.is_empty() || t.category_final == cat)
        .filter(|t| !only_random || t.is_random)
        .collect();
    out.sort_by(|a, b| b.txn.date.cmp(&a.txn.date).then(a.txn.amount.cmp(&b.txn.amount)));
    let total = out.len();
    let page: Vec<_> = out.into_iter().skip(offset).take(limit).collect();
    json!({"total": total, "items": page})
}

fn vendors(l: &Ledger) -> Value {
    let rules = l.rules();
    let mut m: std::collections::BTreeMap<String, (u32, i64, String)> = Default::default();
    for t in l.list::<Txn>(TXN) {
        // The vendor's category, ignoring one-off overrides.
        let c = l.category_of(&Txn { category: String::new(), ..t.clone() }, &rules);
        let e = m.entry(t.vendor.clone()).or_insert((0, 0, c));
        e.0 += 1;
        e.1 += -t.amount;
    }
    let mut v: Vec<Value> = m
        .into_iter()
        .map(|(k, (n, total, c))| json!({"vendor": k, "name": crate::categorize::display_name(&k), "count": n, "total": total, "category": c, "rule": rules.contains_key(&k)}))
        .collect();
    v.sort_by(|a, b| b["total"].as_i64().cmp(&a["total"].as_i64()));
    json!(v)
}

fn export_csv(l: &Ledger) -> String {
    let rules = l.rules();
    let accounts: std::collections::HashMap<String, String> = l.accounts().into_iter().map(|a| (a.id, a.name)).collect();
    let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    let mut out = String::from("Date,Account,Payee,Vendor,Category,Amount,Memo\n");
    let mut ts: Vec<Txn> = l.list(TXN);
    ts.sort_by(|a, b| a.date.cmp(&b.date));
    for t in ts {
        out.push_str(&format!(
            "{},{},{},{},{},{:.2},{}\n",
            t.date,
            q(accounts.get(&t.account).map(|s| s.as_str()).unwrap_or("")),
            q(&t.payee),
            q(&crate::categorize::display_name(&t.vendor)),
            q(&l.category_of(&t, &rules)),
            t.amount as f64 / 100.0,
            q(&t.memo)
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        App::new(None, None, 1).unwrap().with_params(KdfParams::insecure_test())
    }

    fn call(a: &mut App, v: Value) -> Value {
        serde_json::from_str(&a.call(&v.to_string(), 1_796_000_000_000)).unwrap()
    }

    #[test]
    fn backups_are_encrypted_by_default() {
        let mut a = app();
        a.create("correct horse battery", 1, false).unwrap();
        assert!(call(&mut a, json!({"cmd": "backup_create"}))["error"].is_string(), "no passphrase, no plain backup");
        let r = call(&mut a, json!({"cmd": "backup_create", "passphrase": "tulip orbit kettle"}));
        assert_eq!(r["encrypted"], true);
        call(&mut a, json!({"cmd": "set_setting", "key": "backup_pass", "value": "tulip orbit kettle"}));
        let r = call(&mut a, json!({"cmd": "backup_create"}));
        assert!(crate::backup::is_encrypted(&crate::unb64(r["data"].as_str().unwrap()).unwrap()));
        call(&mut a, json!({"cmd": "set_setting", "key": "backup_pass", "value": ""}));
        call(&mut a, json!({"cmd": "set_setting", "key": "backup_unencrypted", "value": true}));
        assert_eq!(call(&mut a, json!({"cmd": "backup_create"}))["encrypted"], false);
        // The strength meter works on the lock screen.
        a.lock();
        assert_eq!(call(&mut a, json!({"cmd": "pass_strength", "pass": "password"}))["score"], 0);
    }

    #[test]
    fn onboarding_preview_reads_the_typed_profile() {
        let mut a = app();
        a.create("correct horse battery", 1, false).unwrap();
        let r = call(&mut a, json!({"cmd": "onboarding_preview", "profile": {"state": "NY", "metro": "nyc", "age": 30, "household": 1, "income": 9_000_000}}));
        assert_eq!(r["place"], "New York City");
        assert_eq!(r["rent"], 310_000);
        assert!(r["take_home"].as_i64().unwrap() > 400_000);
        assert!(r["salary"]["verdict"].is_string());
        assert_eq!(r["stocks"].as_i64().unwrap() + r["bonds"].as_i64().unwrap(), 100);
        // Blank income: no salary check, and nothing was saved.
        let r = call(&mut a, json!({"cmd": "onboarding_preview", "profile": {"state": "TX"}}));
        assert!(r["salary"].is_null() && r["rent"].is_null());
        assert_eq!(r["place"], "Texas");
        assert!(call(&mut a, json!({"cmd": "settings"}))["profile"].is_null());
    }

    #[test]
    fn vault_is_saved_in_format_2() {
        let mut a = app();
        a.create("correct horse battery", 1, false).unwrap();
        let b = a.take_vault_bytes().unwrap();
        assert_eq!(&b[..8], b"FBVAULT2");
        let mut a2 = App::new(Some(&b), None, 1).unwrap().with_params(KdfParams::insecure_test());
        a2.unlock("correct horse battery", 5).unwrap();
        assert!(a2.unlock_token().is_some());
    }

    #[test]
    fn locked_until_unlocked_and_lockout() {
        let now = 1_796_000_000_000;
        let mut a = app();
        a.create("my secret", now, false).unwrap();
        let bytes = a.take_vault_bytes().unwrap();
        let mut b = App::new(Some(&bytes), None, 2).unwrap();
        assert_eq!(call(&mut b, json!({"cmd":"overview"}))["error"], "Locked");
        for i in 0..5 {
            assert!(b.unlock("nope", now + i).is_err());
        }
        assert!(b.status(now + 5).wait_ms > 0, "slowed down after repeated failures");
        assert!(b.unlock("my secret", now + 5).unwrap_err().contains("Wait"));
        b.unlock("my secret", now + 60_000).unwrap();
        assert!(call(&mut b, json!({"cmd":"overview"})).get("net_worth").is_some());
        call(&mut b, json!({"cmd":"put","kind":"account","value":{"id":"rx","name":"Roth","kind":"checking","subtype":"roth_ira","balance":100}}));
        let a = call(&mut b, json!({"cmd":"list","kind":"account"}));
        let rx = a.as_array().unwrap().iter().find(|x| x["id"] == "rx").unwrap();
        assert_eq!(rx["kind"], "retirement");
        assert!(call(&mut b, json!({"cmd":"net_worth"})).get("after_tax").is_some());
        assert!(call(&mut b, json!({"cmd":"account_mix"})).get("recs").is_some());
        assert!(call(&mut b, json!({"cmd":"account_types"}))["types"].as_array().unwrap().len() > 30);
        b.lock();
        assert_eq!(call(&mut b, json!({"cmd":"list","kind":"account"}))["error"], "Locked");
    }

    #[test]
    fn decoy_passcode_opens_fake_data_and_cannot_touch_real() {
        let now = 1_796_000_000_000;
        let mut a = app();
        a.create("real-pass", now, false).unwrap();
        call(&mut a, json!({"cmd":"put","kind":"account","value":{"name":"Real Checking","kind":"checking","balance":4242}}));
        assert_eq!(call(&mut a, json!({"cmd":"set_decoy","pass":"1234"}))["ok"], true);
        let bytes = a.take_vault_bytes().unwrap();

        let mut d = App::new(Some(&bytes), None, 1).unwrap();
        d.unlock("1234", now).unwrap();
        let accts = call(&mut d, json!({"cmd":"list","kind":"account"}));
        assert!(accts.as_array().unwrap().len() >= 5);
        assert!(!accts.to_string().contains("Real Checking"));
        // Settings look like the real thing, and the decoy flag is hidden.
        assert!(!call(&mut d, json!({"cmd":"settings"})).to_string().contains("_decoy"));
        // Trying to set a decoy from inside the decoy must not overwrite the real data.
        call(&mut d, json!({"cmd":"set_decoy","pass":"real-pass2"}));
        call(&mut d, json!({"cmd":"clear_decoy"}));
        let bytes2 = d.take_vault_bytes().unwrap();
        let mut r = App::new(Some(&bytes2), None, 1).unwrap();
        r.unlock("real-pass", now).unwrap();
        assert!(call(&mut r, json!({"cmd":"list","kind":"account"})).to_string().contains("Real Checking"));
        let mut d2 = App::new(Some(&bytes2), None, 1).unwrap();
        assert!(d2.unlock("1234", now).is_ok(), "decoy still opens");
    }

    #[test]
    fn biometric_token_unlocks() {
        let now = 1_796_000_000_000;
        let mut a = app();
        a.create("abcdef", now, true).unwrap();
        let tok = a.unlock_token().unwrap();
        let bytes = a.take_vault_bytes().unwrap();
        let mut b = App::new(Some(&bytes), None, 1).unwrap();
        b.unlock_with_token(&tok, now).unwrap();
        assert!(b.is_unlocked());
    }

    #[test]
    fn fingerprint_can_open_the_decoy() {
        let now = 1_796_000_000_000;
        let mut a = app();
        a.create("real-pass", now, false).unwrap();
        call(&mut a, json!({"cmd":"put","kind":"account","value":{"name":"Real Checking","kind":"checking","balance":4242}}));
        // Opens a saved vault with a token and says whether it's the real budget.
        let opens_real = |bytes: &[u8], tok: &str| {
            let mut x = App::new(Some(bytes), None, 1).unwrap();
            x.unlock_with_token(tok, now).map(|_| call(&mut x, json!({"cmd":"list","kind":"account"})).to_string().contains("Real Checking"))
        };
        assert!(call(&mut a, json!({"cmd":"set_bio_opens","opens":"decoy"})).get("error").is_some(), "no decoy yet");
        let real_tok = a.unlock_token().unwrap();
        call(&mut a, json!({"cmd":"set_decoy","pass":"1234"}));
        assert_eq!(a.unlock_token().unwrap(), real_tok, "setting a decoy alone doesn't move the fingerprint");
        assert_eq!(call(&mut a, json!({"cmd":"decoy_status"})), json!({"enabled":true,"can_bio":true,"bio_opens":"real","bio_chosen":false}));

        let tok = call(&mut a, json!({"cmd":"set_bio_opens","opens":"decoy"}))["token"].as_str().unwrap().to_string();
        let bytes = a.take_vault_bytes().unwrap();
        assert_eq!(opens_real(&bytes, &tok), Ok(false));
        assert_eq!(opens_real(&bytes, &real_tok), Ok(true));
        // The choice and the key are remembered after unlocking again, and a new decoy
        // passcode doesn't break the fingerprint.
        let mut b = App::new(Some(&bytes), None, 1).unwrap().with_params(KdfParams::insecure_test());
        b.unlock("real-pass", now).unwrap();
        assert_eq!(b.unlock_token().unwrap(), tok);
        assert_eq!(call(&mut b, json!({"cmd":"set_decoy","pass":"5678","source":"generated"}))["ok"], true);
        let bytes = b.take_vault_bytes().unwrap();
        assert_eq!(opens_real(&bytes, &tok), Ok(false));
        assert!(App::new(Some(&bytes), None, 1).unwrap().unlock("1234", now).is_err(), "the old passcode is gone");

        // Turning the decoy off asks for the fingerprint to be set up again.
        assert_eq!(call(&mut b, json!({"cmd":"clear_decoy"}))["bio_reset"], true);
        assert_eq!(b.unlock_token().unwrap(), real_tok);
        assert!(opens_real(&b.take_vault_bytes().unwrap(), &tok).is_err());
    }

    #[test]
    fn decoy_never_offers_fingerprint_or_reveals_itself() {
        let now = 1_796_000_000_000;
        let mut a = app();
        a.create("real-pass", now, false).unwrap();
        call(&mut a, json!({"cmd":"set_decoy","pass":"1234"}));
        call(&mut a, json!({"cmd":"set_bio_opens","opens":"decoy"}));
        assert_eq!(call(&mut a, json!({"cmd":"bio_offer"}))["offer"], true);
        let real_tok = token_of(a.unlocked.as_ref().unwrap());
        let mut d = App::new(Some(&a.take_vault_bytes().unwrap()), None, 1).unwrap();
        d.unlock("1234", now).unwrap();
        assert_eq!(call(&mut d, json!({"cmd":"bio_offer"}))["offer"], false);
        // Looks like an app where no decoy was ever set, and never hands out the real key.
        assert_eq!(call(&mut d, json!({"cmd":"decoy_status"})), json!({"enabled":false,"can_bio":false,"bio_opens":"real","bio_chosen":false}));
        for opens in ["real", "decoy"] {
            assert_ne!(call(&mut d, json!({"cmd":"set_bio_opens","opens":opens}))["token"], json!(real_tok));
        }
        assert!(!serde_json::to_string(d.ledger().unwrap()).unwrap().contains(&real_tok));
    }

    /// Data from inside a decoy used to mark the real budget as a decoy, and the next day's
    /// refresh then replaced it with made-up numbers.
    #[test]
    fn decoy_marks_never_reach_the_real_budget() {
        let now = 1_796_000_000_000;
        let mut a = app();
        a.create("real-pass", now, false).unwrap();
        call(&mut a, json!({"cmd":"set_decoy","pass":"1234","source":"generated"}));
        let mut d = App::new(Some(&a.take_vault_bytes().unwrap()), None, 1).unwrap();
        d.unlock("1234", now).unwrap();
        let backup = crate::b64(&crate::backup::create(d.ledger().unwrap(), "2026-12-01", None));
        let key = [7u8; 32];
        let batch = crate::b64(&crate::sync::seal_batch(&key, &d.ledger().unwrap().store.snapshot_ops()));
        for via in [json!({"cmd":"backup_restore","data":backup}), json!({"cmd":"sync_pull_apply","batches":[{"data":batch}]})] {
            let mut r = app();
            r.create("other-pass", now, false).unwrap();
            r.ledger_mut().unwrap().set_setting(now, "sync_key", json!(crate::b64(&key)));
            assert!(call(&mut r, via).get("error").is_none());
            assert!(!r.is_decoy());
            call(&mut r, json!({"cmd":"put","kind":"account","value":{"name":"Real Checking","kind":"checking"}}));
            let mut next = App::new(Some(&r.take_vault_bytes().unwrap()), None, 1).unwrap();
            next.unlock("other-pass", now + 2 * 86_400_000).unwrap();
            assert!(call(&mut next, json!({"cmd":"list","kind":"account"})).to_string().contains("Real Checking"));
        }
    }

    #[test]
    fn decoy_state_stays_on_this_device() {
        let now = 1_796_000_000_000;
        let mut a = app();
        a.create("device-a", now, false).unwrap();
        call(&mut a, json!({"cmd":"sync_setup","server":"http://localhost:8080"}));
        call(&mut a, json!({"cmd":"set_decoy","pass":"1234"}));
        let code = call(&mut a, json!({"cmd":"sync_link_code"}))["code"].clone();
        let push = call(&mut a, json!({"cmd":"sync_push"}));
        let mut b = App::new(None, None, 2).unwrap().with_params(KdfParams::insecure_test());
        b.create("device-b", now, false).unwrap();
        call(&mut b, json!({"cmd":"sync_setup","code": code}));
        call(&mut b, json!({"cmd":"sync_pull_apply","batches": push["batches"], "cursor": 1}));
        assert_eq!(call(&mut b, json!({"cmd":"decoy_status"}))["enabled"], false, "device B has no decoy");
        // Restoring a backup keeps this device's decoy.
        let data = crate::b64(&crate::backup::create(b.ledger().unwrap(), "2026-12-01", None));
        call(&mut a, json!({"cmd":"backup_restore","data":data}));
        assert_eq!(call(&mut a, json!({"cmd":"decoy_status"}))["can_bio"], true);
    }

    #[test]
    fn two_devices_sync_end_to_end() {
        let now = 1_796_000_000_000;
        let mut a = app();
        a.create("device-a", now, false).unwrap();
        call(&mut a, json!({"cmd":"sync_setup","server":"http://localhost:8080"}));
        call(&mut a, json!({"cmd":"put","kind":"account","value":{"id":"x","name":"Joint","kind":"checking"}}));
        let code = call(&mut a, json!({"cmd":"sync_link_code"}))["code"].as_str().unwrap().to_string();
        let push = call(&mut a, json!({"cmd":"sync_push"}));
        let mut b = App::new(None, None, 2).unwrap().with_params(KdfParams::insecure_test());
        b.create("device-b", now, false).unwrap();
        call(&mut b, json!({"cmd":"sync_setup","code": code}));
        let r = call(&mut b, json!({"cmd":"sync_pull_apply","batches": push["batches"], "cursor": 1}));
        assert_eq!(r["unreadable"], 0);
        assert!(call(&mut b, json!({"cmd":"list","kind":"account"})).to_string().contains("Joint"));
        call(&mut a, json!({"cmd":"sync_ack","ops": push["ops"]}));
        assert_eq!(call(&mut a, json!({"cmd":"diagnostics"}))["outbox"], 0);
    }

    #[test]
    fn wipe_after_failures_when_enabled() {
        let now = 1_796_000_000_000;
        let mut a = app();
        a.create("abcdef", now, false).unwrap();
        call(&mut a, json!({"cmd":"set_wipe_after","n":5}));
        let bytes = a.take_vault_bytes().unwrap();
        let mut b = App::new(Some(&bytes), Some(&a.guard_json()), 1).unwrap();
        let mut t = now;
        for _ in 0..5 {
            t += 10_000_000;
            let _ = b.unlock("wrong", t);
        }
        assert!(!b.status(t).has_vault);
    }
}
