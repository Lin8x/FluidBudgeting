# Self-hosting the server

The server is optional. The apps work fully offline on their own. Run it if you want to:

* **sync** between your devices (end-to-end encrypted: the server only stores sealed blobs),
* **use the web app** from your own address,
* let **browsers** reach SimpleFIN and price APIs (they block cross-site requests; the server relays to an allow-list),
* send **backups** to SFTP, FTP, SMB, Google Drive, OneDrive or Dropbox through rclone,
* keep a **scheduled backup** of the sync database.

## Docker Compose

```sh
curl -fsSLO https://raw.githubusercontent.com/Lin8x/FluidBudgeting/main/compose.yaml
docker compose up -d
```

Open http://localhost:8080. The container is distroless, runs as a non-root user, has a
read-only root file system and drops all capabilities.

Templates for other platforms are in [`deploy/`](../deploy): **Portainer** (stack), **Unraid**
(Community Applications XML), **TrueNAS SCALE** and **CasaOS**.

Without Docker: download `fluidbudgeting-server-linux-x86_64` (or `-aarch64`) from a release, or
`nix run github:Lin8x/FluidBudgeting#fluidbudgeting-server`. NixOS users can import
`nixosModules.server` from the flake.

## HTTPS (required for other devices)

Browsers only allow passkeys, service workers and the clipboard on HTTPS, and the apps refuse
plain-HTTP servers other than `localhost`. Put the server behind a reverse proxy and set
`FB_TRUST_PROXY=true` so rate limits see real client addresses.

* [Caddy](../deploy/proxy/Caddyfile) (automatic certificates)
* [nginx](../deploy/proxy/nginx.conf)
* [Traefik](../deploy/proxy/traefik.yml)

Each example also shows **single sign-on** (OIDC through Authelia, Authentik, oauth2-proxy or
Cloudflare Access) as forward-auth in front of the web app. Sync endpoints stay protected by
per-device tokens, so the apps keep working.

## Settings

All configuration is environment variables.

| Variable | Default | What it does |
|---|---|---|
| `FB_PORT` | `8080` | Port to listen on |
| `FB_DATA_DIR` | `/data` | Where the SQLite database lives (mount a volume here) |
| `FB_WEB_DIR` | `/app/web` | The web app files to serve (empty to serve none) |
| `FB_INVITE` | *(empty)* | Invite code needed by every device after the first. Set this on any server reachable from the internet. |
| `FB_MAX_DEVICES` | `20` | Maximum linked devices |
| `FB_TRUST_PROXY` | `false` | Trust `X-Forwarded-For` from your reverse proxy |
| `FB_METRICS` | `false` | Prometheus metrics at `/metrics` |
| `FB_LOG` | `info` | `error`, `warn`, `info`, `debug` |
| `FB_LOG_FORMAT` | `text` | `json` for structured logs |
| `FB_RCLONE_CONFIG` | *(empty)* | Path to an `rclone.conf` that defines backup remotes |
| `FB_BACKUP_REMOTE` | *(empty)* | rclone destination for the server's own database backup, like `b2:bucket/fluidbudgeting` |
| `FB_BACKUP_CRON` | `0 3 * * *` | When that backup runs (five-field cron, server time) |
| `FB_SELF_UPDATE` | `false` | Let the app's **Update server** button pull the new image and recreate the container (needs the Docker socket mounted; rolls back if the new one fails its health check) |

Logs never contain amounts, names, tokens or sync data.

## Health and monitoring

* `GET /healthz`: the process is up.
* `GET /readyz`: the database is writable.
* `GET /metrics`: Prometheus text format (when `FB_METRICS=true`).
* The image has a `HEALTHCHECK` (`fluidbudgeting-server healthcheck`), so `docker ps` shows health.

## Devices

The first device to register owns the server. Others need `FB_INVITE` if you set it. Link a new
device in **Settings > Sync > Show link code** (QR code or text); the code contains the sync
encryption key, which never reaches the server. Remove a lost device in the same screen; its token
stops working immediately.

## Backups of the server itself

The server only holds encrypted sync batches, so losing it loses no data as long as one device
still has its vault. For faster recovery set `FB_BACKUP_REMOTE`, or back up the `/data` volume.

## Updating

* `docker compose pull && docker compose up -d`, or Watchtower, or the in-app **Update server**
  button with `FB_SELF_UPDATE=true`.
* Image tags: `latest` (stable), `beta` (newest, including pre-releases), and `1.2.3` / `1.2` pins.
* Every image is signed; see [verify.md](verify.md#docker-image).
