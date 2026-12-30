//! Home Assistant: switch lights and plugs, run scenes and scripts, and show a sensor on the bot,
//! through Home Assistant's REST API with a long-lived access token (kept in deskbot_keys.json).

use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde_json::{Value, json};

use crate::app::hub;

fn base() -> Result<String> {
    let url = hub().cfg().home_assistant.url.trim().trim_end_matches('/').to_string();
    if url.is_empty() {
        bail!("add your Home Assistant address on the Integrations page");
    }
    Ok(url)
}

async fn call(method: reqwest::Method, path: &str, body: Option<Value>) -> Result<Value> {
    let token = hub().key("ha_token").ok_or_else(|| anyhow!("add a Home Assistant access token on the Integrations page"))?;
    let mut req = crate::httpcap::client().request(method, format!("{}/api{path}", base()?)).bearer_auth(token).timeout(Duration::from_secs(10));
    if let Some(b) = body {
        req = req.json(&b);
    }
    let r = req.send().await.context("couldn't reach Home Assistant: check the address, and that this PC is on the same network")?;
    let status = r.status();
    let text = crate::httpcap::text(r, crate::httpcap::CAP_JSON, "Home Assistant").await.unwrap_or_default();
    match status.as_u16() {
        200 | 201 => Ok(serde_json::from_str(&text).unwrap_or(Value::Null)),
        401 => bail!("Home Assistant didn't accept the access token"),
        404 => bail!("Home Assistant doesn't know that (check the entity)"),
        c => bail!("Home Assistant: {c} {}", text.chars().take(120).collect::<String>()),
    }
}

/// The friendly name and state of an entity, as the bot shows it: "Living room: 21.5 °C".
fn describe(s: &Value) -> String {
    let name = s["attributes"]["friendly_name"].as_str().or(s["entity_id"].as_str()).unwrap_or("?");
    let state = s["state"].as_str().unwrap_or("?");
    let unit = s["attributes"]["unit_of_measurement"].as_str().unwrap_or("");
    let state = match state {
        "on" => "on",
        "off" => "off",
        "unavailable" => "unavailable",
        s => s,
    };
    if unit.is_empty() { format!("{name}: {state}") } else { format!("{name}: {state} {unit}") }
}

/// Run a Home Assistant button. Returns the message for the bot.
pub async fn run(cmd: &str, entity: &str) -> Result<String> {
    let entity = entity.trim();
    if entity.is_empty() || !entity.contains('.') {
        bail!("pick a Home Assistant entity for this button");
    }
    let domain = entity.split('.').next().unwrap_or("");
    let service: String = match (cmd, domain) {
        ("show", _) => {
            let s = call(reqwest::Method::GET, &format!("/states/{entity}"), None).await?;
            return Ok(describe(&s));
        }
        // scenes and scripts are "turned on" to run them; buttons are pressed
        (_, "scene") => "scene/turn_on".into(),
        (_, "script") => "script/turn_on".into(),
        (_, "button" | "input_button") => format!("{domain}/press"),
        ("on", _) => "homeassistant/turn_on".into(),
        ("off", _) => "homeassistant/turn_off".into(),
        _ => "homeassistant/toggle".into(),
    };
    call(reqwest::Method::POST, &format!("/services/{service}"), Some(json!({"entity_id": entity}))).await?;
    // say what it is now, when that means something
    if ["scene", "script", "button", "input_button"].contains(&domain) {
        return Ok("Done".into());
    }
    tokio::time::sleep(Duration::from_millis(400)).await;
    Ok(call(reqwest::Method::GET, &format!("/states/{entity}"), None).await.map(|s| describe(&s)).unwrap_or_else(|_| "Done".into()))
}

/// Entities to pick from in the app: id, name, state, area of use.
pub async fn entities() -> Result<Value> {
    let all = call(reqwest::Method::GET, "/states", None).await?;
    let useful = ["light", "switch", "fan", "scene", "script", "cover", "lock", "climate", "media_player", "sensor", "binary_sensor", "input_boolean", "button", "input_button", "automation"];
    let mut list: Vec<Value> = all
        .as_array()
        .map(|a| a.as_slice())
        .unwrap_or(&[])
        .iter()
        .filter(|s| s["entity_id"].as_str().is_some_and(|e| useful.contains(&e.split('.').next().unwrap_or(""))))
        .map(|s| json!({"id": s["entity_id"], "name": s["attributes"]["friendly_name"].as_str().or(s["entity_id"].as_str()), "state": s["state"]}))
        .collect();
    list.sort_by_key(|e| e["id"].as_str().unwrap_or("").to_string());
    Ok(json!(list))
}

/// For the Integrations page.
pub async fn status() -> Value {
    let url = hub().cfg().home_assistant.url.clone();
    let has_token = hub().key("ha_token").is_some();
    if url.trim().is_empty() || !has_token {
        return json!({"url": url, "has_token": has_token, "connected": false});
    }
    match call(reqwest::Method::GET, "/config", None).await {
        Ok(c) => json!({"url": url, "has_token": true, "connected": true, "name": c["location_name"], "version": c["version"]}),
        Err(e) => json!({"url": url, "has_token": true, "connected": false, "error": e.to_string()}),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn describes() {
        let s = serde_json::json!({"entity_id": "sensor.t", "state": "21.5", "attributes": {"friendly_name": "Office", "unit_of_measurement": "°C"}});
        assert_eq!(super::describe(&s), "Office: 21.5 °C");
        let s = serde_json::json!({"entity_id": "light.desk", "state": "on", "attributes": {}});
        assert_eq!(super::describe(&s), "light.desk: on");
    }
}
