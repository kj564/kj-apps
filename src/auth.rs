//! OAuth device-flow login (public TV client, as ytmusicapi uses).
//! Ported from the previous JS app: same localStorage key/shape
//! (`ytm.auth` = {oauth:{access,refresh,exp}} | {cookie}), same Google
//! endpoints, browser talks to Google directly (CORS open there).

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

const CLIENT_ID: &str =
    "861556708454-d6dlm3lh05idd8npek18k6be8ba3oc68.apps.googleusercontent.com";
const CLIENT_SECRET: &str = "SboVhoG9s0rNafixCSGGKXAT";
const SCOPE: &str = "https://www.googleapis.com/auth/youtube";

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct OAuth {
    pub access: String,
    pub refresh: String,
    pub exp: f64, // epoch ms
}

#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Auth {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oauth: Option<OAuth>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cookie: Option<String>,
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

pub fn load() -> Option<Auth> {
    let raw = storage()?.get_item("ytm.auth").ok()??;
    serde_json::from_str(&raw).ok()
}

pub fn save(auth: Option<&Auth>) {
    if let Some(s) = storage() {
        let v = match auth {
            Some(a) => serde_json::to_string(a).unwrap_or_else(|_| "null".into()),
            None => "null".into(),
        };
        let _ = s.set_item("ytm.auth", &v);
    }
}

fn form_encode(fields: &[(&str, &str)]) -> String {
    fields
        .iter()
        .map(|(k, v)| {
            format!(
                "{}={}",
                js_sys::encode_uri_component(k)
                    .as_string()
                    .unwrap_or_default(),
                js_sys::encode_uri_component(v)
                    .as_string()
                    .unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join("&")
}

/// POST form, returns (ok, json). Network error -> Err.
pub async fn oauth_form(
    url: &str,
    fields: &[(&str, &str)],
) -> Result<(bool, serde_json::Value), String> {
    let headers = web_sys::Headers::new().map_err(|_| "headers")?;
    headers
        .append("Content-Type", "application/x-www-form-urlencoded")
        .map_err(|_| "headers")?;
    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    init.set_headers(&headers);
    init.set_body(&JsValue::from_str(&form_encode(fields)));
    let window = web_sys::window().ok_or("no window")?;
    let resp: web_sys::Response =
        wasm_bindgen_futures::JsFuture::from(window.fetch_with_str_and_init(url, &init))
            .await
            .map_err(|_| "network".to_string())?
            .dyn_into()
            .map_err(|_| "bad response".to_string())?;
    let ok = resp.ok();
    let text: String = wasm_bindgen_futures::JsFuture::from(
        resp.text().map_err(|_| "no text".to_string())?,
    )
    .await
    .map_err(|_| "read".to_string())?
    .as_string()
    .unwrap_or_default();
    Ok((ok, serde_json::from_str(&text).unwrap_or_default()))
}

pub struct DeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub expires_in: f64,
    pub interval: f64,
}

pub async fn request_device_code() -> Result<DeviceCode, String> {
    let (ok, d) = oauth_form(
        "https://oauth2.googleapis.com/device/code",
        &[("client_id", CLIENT_ID), ("scope", SCOPE)],
    )
    .await?;
    if !ok || d.get("device_code").and_then(|v| v.as_str()).is_none() {
        return Err("Gagal meminta kode. Coba lagi.".into());
    }
    Ok(DeviceCode {
        device_code: d["device_code"].as_str().unwrap_or_default().to_owned(),
        user_code: d["user_code"].as_str().unwrap_or_default().to_owned(),
        expires_in: d["expires_in"].as_f64().unwrap_or(1800.0),
        interval: d["interval"].as_f64().unwrap_or(5.0),
    })
}

/// One poll. Ok(true)=logged in & saved, Ok(false)=keep polling,
/// Err(msg)=stop with message.
pub async fn poll_once(device_code: &str) -> Result<bool, String> {
    let (ok, d) = match oauth_form(
        "https://oauth2.googleapis.com/token",
        &[
            ("client_id", CLIENT_ID),
            ("client_secret", CLIENT_SECRET),
            ("device_code", device_code),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device-code"),
        ],
    )
    .await
    {
        Ok(v) => v,
        Err(_) => return Ok(false), // network error = pending, as JS app
    };
    if ok {
        if let Some(access) = d.get("access_token").and_then(|v| v.as_str()) {
            let auth = Auth {
                oauth: Some(OAuth {
                    access: access.to_owned(),
                    refresh: d["refresh_token"].as_str().unwrap_or_default().to_owned(),
                    exp: js_sys::Date::now()
                        + d["expires_in"].as_f64().unwrap_or(3600.0) * 1000.0,
                }),
                cookie: None,
            };
            save(Some(&auth));
            return Ok(true);
        }
    }
    match d.get("error").and_then(|v| v.as_str()) {
        Some("authorization_pending") | Some("slow_down") => Ok(false),
        Some(e) => Err(format!("Login gagal: {e}")),
        None => Ok(false),
    }
}

pub fn is_slow_down(d: &serde_json::Value) -> bool {
    d.get("error").and_then(|v| v.as_str()) == Some("slow_down")
}

pub async fn ensure_access_token() -> Option<String> {
    let mut auth = load()?;
    let oauth = auth.oauth.as_ref()?;
    if !oauth.access.is_empty() && oauth.exp > js_sys::Date::now() + 60_000.0 {
        return Some(oauth.access.clone());
    }
    if oauth.refresh.is_empty() {
        return None;
    }
    let refresh = oauth.refresh.clone();
    let (ok, d) = oauth_form(
        "https://oauth2.googleapis.com/token",
        &[
            ("client_id", CLIENT_ID),
            ("client_secret", CLIENT_SECRET),
            ("refresh_token", &refresh),
            ("grant_type", "refresh_token"),
        ],
    )
    .await
    .ok()?;
    if !ok {
        return None;
    }
    let access = d.get("access_token")?.as_str()?.to_owned();
    auth.oauth = Some(OAuth {
        access: access.clone(),
        refresh,
        exp: js_sys::Date::now() + d["expires_in"].as_f64().unwrap_or(3600.0) * 1000.0,
    });
    save(Some(&auth));
    Some(access)
}

pub async fn sleep_ms(ms: i32) {
    let promise = js_sys::Promise::new(&mut |resolve, _reject| {
        if let Some(w) = web_sys::window() {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
}

/// Synchronous cached token for the tap-gesture play path (no await).
pub fn cached_access_token() -> Option<String> {
    let auth = load()?;
    let oauth = auth.oauth.as_ref()?;
    (!oauth.access.is_empty() && oauth.exp > js_sys::Date::now() + 60_000.0)
        .then(|| oauth.access.clone())
}
