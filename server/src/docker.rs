//! Optional Docker self-update (FB_SELF_UPDATE=1 and /var/run/docker.sock mounted).
//!
//! A container can't replace itself, so "Update now":
//! 1. pulls the new image,
//! 2. starts a short-lived helper container from it (`recreate` mode),
//! 3. the helper stops this container, creates a new one with the same settings and
//!    the new image, waits for it to become healthy, and only then removes the old
//!    one. If the new one doesn't come up, the old container is restored.

use serde_json::{json, Value};
use std::time::Duration;

const SOCK: &str = "/var/run/docker.sock";
const IMAGE: &str = "ghcr.io/lin8x/fluidbudgeting";

pub fn socket_available() -> bool {
    std::path::Path::new(SOCK).exists()
}

#[cfg(unix)]
async fn api(method: &str, path: &str, body: Option<Value>) -> Result<(u16, Value), String> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut s = tokio::net::UnixStream::connect(SOCK).await.map_err(|e| format!("docker socket: {e}"))?;
    let b = body.map(|b| b.to_string()).unwrap_or_default();
    let req = format!("{method} {path} HTTP/1.0\r\nHost: docker\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{b}", b.len());
    s.write_all(req.as_bytes()).await.map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    s.read_to_end(&mut out).await.map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&out);
    let (head, body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let status = head.split_whitespace().nth(1).and_then(|c| c.parse().ok()).unwrap_or(0);
    // Pull responses are a stream of JSON lines; keep the last one.
    let v = serde_json::from_str(body).or_else(|_| serde_json::from_str(body.lines().last().unwrap_or("null"))).unwrap_or(Value::Null);
    Ok((status, v))
}

#[cfg(not(unix))]
async fn api(_m: &str, _p: &str, _b: Option<Value>) -> Result<(u16, Value), String> {
    Err("Docker self-update needs a Unix socket".into())
}

fn ok(code: u16) -> bool {
    (200..300).contains(&code)
}

pub async fn latest_version() -> Option<String> {
    let c = reqwest::Client::builder().user_agent("FluidBudgeting-server").timeout(Duration::from_secs(20)).build().ok()?;
    let v: Value = c.get("https://api.github.com/repos/Lin8x/FluidBudgeting/releases/latest").send().await.ok()?.json().await.ok()?;
    Some(v["tag_name"].as_str()?.trim_start_matches('v').to_string())
}

pub async fn self_update() -> Result<(), String> {
    if !socket_available() {
        return Err("Mount /var/run/docker.sock to update from the app".into());
    }
    let me = std::env::var("HOSTNAME").map_err(|_| "Can't tell which container this is")?;
    let (c, _) = api("POST", &format!("/images/create?fromImage={IMAGE}&tag=latest"), None).await?;
    if !ok(c) {
        return Err(format!("Pulling the image failed ({c})"));
    }
    let image = format!("{IMAGE}:latest");
    let (c, v) = api(
        "POST",
        "/containers/create",
        Some(json!({
            "Image": image,
            "Cmd": ["recreate", me, image],
            "HostConfig": { "Binds": [format!("{SOCK}:{SOCK}")], "AutoRemove": true }
        })),
    )
    .await?;
    if !ok(c) {
        return Err(format!("Couldn't start the update helper ({c})"));
    }
    let id = v["Id"].as_str().unwrap_or_default().to_string();
    api("POST", &format!("/containers/{id}/start"), None).await?;
    Ok(())
}

async fn healthy(id: &str) -> bool {
    for _ in 0..40 {
        tokio::time::sleep(Duration::from_secs(3)).await;
        if let Ok((_, v)) = api("GET", &format!("/containers/{id}/json"), None).await {
            let st = &v["State"];
            match st["Health"]["Status"].as_str() {
                Some("healthy") => return true,
                Some("unhealthy") => return false,
                None if st["Running"].as_bool() == Some(true) => return true,
                _ => {}
            }
        }
    }
    false
}

/// Helper mode. Returns the process exit code.
pub async fn recreate(old: String, image: String) -> i32 {
    match recreate_inner(&old, &image).await {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("self-update failed: {e}");
            1
        }
    }
}

async fn recreate_inner(old: &str, image: &str) -> Result<(), String> {
    let (c, info) = api("GET", &format!("/containers/{old}/json"), None).await?;
    if !ok(c) {
        return Err(format!("inspect {old}: {c}"));
    }
    let name = info["Name"].as_str().unwrap_or("").trim_start_matches('/').to_string();
    let mut config = info["Config"].clone();
    config["Image"] = json!(image);
    config["HostConfig"] = info["HostConfig"].clone();
    let mut endpoints = serde_json::Map::new();
    if let Some(nets) = info["NetworkSettings"]["Networks"].as_object() {
        for (n, e) in nets {
            endpoints.insert(n.clone(), json!({ "Aliases": e["Aliases"], "IPAMConfig": e["IPAMConfig"] }));
        }
    }
    config["NetworkingConfig"] = json!({ "EndpointsConfig": endpoints });
    let backup = format!("{name}-previous");
    api("POST", &format!("/containers/{old}/stop?t=20"), None).await?;
    api("POST", &format!("/containers/{old}/rename?name={backup}"), None).await?;
    let (c, v) = api("POST", &format!("/containers/create?name={name}"), Some(config)).await?;
    let new_id = v["Id"].as_str().unwrap_or("").to_string();
    let started = ok(c) && ok(api("POST", &format!("/containers/{new_id}/start"), None).await?.0);
    if started && healthy(&new_id).await {
        api("DELETE", &format!("/containers/{old}?force=true"), None).await?;
        return Ok(());
    }
    // Roll back to the previous container.
    if !new_id.is_empty() {
        let _ = api("DELETE", &format!("/containers/{new_id}?force=true"), None).await;
    }
    api("POST", &format!("/containers/{old}/rename?name={name}"), None).await?;
    api("POST", &format!("/containers/{old}/start"), None).await?;
    Err("The new version didn't become healthy; the previous version was restored".into())
}
