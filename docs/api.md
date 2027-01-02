# REST API and CLI

## Server REST API

Everything except health checks needs `Authorization: Bearer <device token>`. Tokens come from
registering a device and are stored hashed on the server. All bodies are JSON.

| Method and path | What it does |
|---|---|
| `GET /healthz` | Liveness |
| `GET /readyz` | Readiness (database writable) |
| `GET /metrics` | Prometheus metrics (if enabled) |
| `POST /v1/devices` | Register: `{"name": "...", "invite": "..."}` returns `{"id", "token"}` |
| `GET /v1/devices` | List linked devices |
| `DELETE /v1/devices/{id}` | Revoke a device |
| `POST /v1/sync/push` | Store sealed batches: `{"batches": [{"id", "data"}]}` (idempotent by id) |
| `GET /v1/sync/pull?after=N` | Batches after cursor `N`: `{"batches", "cursor", "more"}` |
| `POST /v1/relay` | Forward one HTTPS request to the allow-list (SimpleFIN, Stooq, CoinGecko) for browsers |
| `GET /v1/backup/{remote}/?prefix=` | List backups on an rclone remote |
| `PUT /v1/backup/{remote}/{path}` | Upload a backup (already encrypted by the app) |
| `DELETE /v1/backup/{remote}/{path}` | Delete a backup (retention) |
| `GET /v1/server/update` | Server version and whether an update is available |
| `POST /v1/server/update` | Self-update (only with `FB_SELF_UPDATE=true`) |

Requests are rate limited per client. Sync batch contents are encrypted (see [crypto.md](crypto.md)) with a key the
server never sees; the API can't be used to read your data, only to move it between your devices.

## Command line

`fluidbudgeting-cli` opens your vault directly (close the desktop app first). It reads the
passphrase from the terminal or from the file in `FB_PASSPHRASE_FILE`, never from arguments.

```sh
fluidbudgeting-cli overview                                   # net worth, this month, budgets
fluidbudgeting-cli spending --arg from=2026-11-01 --arg to=2026-11-30
fluidbudgeting-cli txns --arg q=coffee --arg limit=20
fluidbudgeting-cli export-csv > transactions.csv
fluidbudgeting-cli import statement.ofx --arg account=<account id>
fluidbudgeting-cli backup ~/fluidbudgeting.fbbackup --encrypt
fluidbudgeting-cli backup-verify ~/fluidbudgeting.fbbackup
fluidbudgeting-cli call '{"cmd":"move_vendor","vendor":"blue bottle","category":"dining"}'
```

`--vault PATH` (or `FB_VAULT`) picks another vault; by default it uses the desktop app's.

Every command the apps use is available through `call`: `list`, `put`, `patch`, `delete`,
`overview`, `net_worth`, `spending`, `monthly`, `budgets`, `recurring`, `forecast`, `txns`,
`vendors`, `move_vendor`, `set_txn_category`, `import`, `export_json`, `export_csv`,
`backup_create`, `backup_verify`, `backup_restore`, `settings`, `set_setting`, `diagnostics`,
`dashboard`, `economy` (`salary`), `onboarding_preview` (`profile`: what a profile would unlock, without saving it), `goals`, `compare` (`period`: `month`, `last_month`,
`month_yoy`, `ytd`), `stats`, `features`, `set_feature` (`id`, `on`), `debts` (`extra`),
`survivability` (`salary`), `apply_standards`, `dismiss_tip` (`id`), `set_random` (`id`,
`value`: `yes`, `no` or empty), `decoy_vendors`, and `set_decoy` (`pass`, `source`: `real` or
`generated`, `exclude`: vendor keys), `decoy_status`, `set_bio_opens` (`opens`: `real` or `decoy`;
returns the token to protect with biometrics) and `bio_offer`.

Your situation lives in the `profile` setting (job title, state, metro, household, children,
age, yearly income in cents, filing status and a few yes/no facts); inflation overrides in
`inflation_assumptions`; feature switches in `features`.
The command reference lives in [`crates/core/src/app.rs`](../crates/core/src/app.rs).

## Import and export formats

* **Import:** CSV (any bank's column layout, detected automatically), OFX, QFX, QIF, and
  FluidBudgeting JSON.
* **Export:** JSON (everything, documented by `"format": "fluidbudgeting-export", "version": 1`)
  and CSV (transactions).
* **Backups:** `.fbbackup` files (versioned, zstd-compressed, encrypted by default with XChaCha20-Poly1305 and Argon2id; see [crypto.md](crypto.md)).
