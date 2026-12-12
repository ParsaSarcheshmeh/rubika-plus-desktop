//! Live Rubika v6 client (`getChats`, `getMessages`, `sendMessage`) with signed AES-256-CBC + RSA-SHA256.

use crate::auth::AuthState;
use crate::{Dialog, Message};
use chrono::{Local, TimeZone};
use reqwest::blocking::Client;
use serde_json::{json, Value};
use std::time::Duration;

const RUBIKA_UA: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/135.0.0.0 Safari/537.36";

fn rubika_client_meta() -> Value {
    json!({
        "app_name": "Main",
        "app_version": "4.4.34",
        "platform": "Web",
        "package": "web.rubika.ir",
        "lang_code": "fa"
    })
}

fn ensure_trailing_slash(url: &str) -> String {
    if url.ends_with('/') {
        url.to_string()
    } else {
        format!("{url}/")
    }
}

fn call_signed_raw(
    api_url: &str,
    token: &str,
    pem: &str,
    method: &str,
    input: Value,
) -> Result<Value, String> {
    let target_url = ensure_trailing_slash(api_url);
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(18))
        .user_agent(RUBIKA_UA)
        .build()
        .map_err(|e| format!("خطا در ساخت کلاینت روبیکا: {e}"))?;

    let inner = json!({
        "method": method,
        "input": input,
        "client": rubika_client_meta()
    });
    let inner_str = serde_json::to_string(&inner).map_err(|e| e.to_string())?;
    let enc = crate::rubika_crypto::encrypt_payload(&inner_str, token)?;
    let sig = if !pem.is_empty() {
        crate::rubika_crypto::sign_data_enc(&enc, pem)?
    } else {
        String::new()
    };
    let envelope = json!({
        "api_version": "6",
        "auth": crate::rubika_crypto::change_auth_type(token),
        "data_enc": enc,
        "sign": sig
    });
    let bytes = serde_json::to_vec(&envelope).map_err(|e| e.to_string())?;

    let resp = client
        .post(&target_url)
        .header("Content-Type", "application/json")
        .header("Content-Length", bytes.len().to_string())
        .header("Origin", "https://web.rubika.ir")
        .header("Referer", "https://web.rubika.ir/")
        .body(bytes)
        .send()
        .map_err(|e| format!("خطای ارتباط با سرور روبیکا: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("پاسخ ناموفق HTTP {} از سرور روبیکا", resp.status()));
    }
    let raw: Value = resp.json().map_err(|e| format!("پاسخ نامعتبر روبیکا: {e}"))?;
    let parsed = if let Some(de) = raw.get("data_enc").and_then(|v| v.as_str()) {
        let dec = crate::rubika_crypto::decrypt_payload(de, token)?;
        serde_json::from_str::<Value>(&dec).map_err(|e| e.to_string())?
    } else {
        raw
    };
    if parsed.get("status").and_then(|v| v.as_str()) != Some("OK") {
        let det = parsed
            .get("status_det")
            .and_then(|v| v.as_str())
            .unwrap_or("UNKNOWN");
        return Err(format!("خطای روبیکا: {det}"));
    }
    Ok(parsed)
}

pub fn register_device_live(
    api_url: &str,
    token: &str,
    private_key_pem: &str,
    device_hash_seed: &str,
) -> Result<(), String> {
    let extracted_digits: String = device_hash_seed
        .chars()
        .filter(|c| c.is_ascii_digit())
        .take(18)
        .collect();
    let device_hash = if extracted_digits.is_empty() {
        "2135000000".to_string()
    } else {
        format!("2{extracted_digits}")
    };
    let input = json!({
        "token": "",
        "lang_code": "fa",
        "token_type": "Web",
        "app_version": "WB_4.4.34",
        "system_version": "Linux",
        "device_model": "Chrome 135",
        "device_hash": device_hash,
        "is_multi_account": false
    });
    let res = call_signed_raw(api_url, token, private_key_pem, "registerDevice", input)?;
    if res.get("status").and_then(|v| v.as_str()) != Some("OK") {
        let det = res
            .get("status_det")
            .and_then(|v| v.as_str())
            .unwrap_or("UNKNOWN");
        return Err(format!("خطا در ثبت دستگاه روبیکا ({det})"));
    }
    Ok(())
}

fn call_signed(auth: &AuthState, method: &str, input: Value) -> Result<Value, String> {
    let token = auth
        .jwt_token
        .as_deref()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "توکن نشست روبیکا موجود نیست؛ دوباره وارد شوید.".to_string())?;
    let pem = auth.private_key_pem.as_deref().unwrap_or("");
    let api_url = auth
        .api_url
        .as_deref()
        .filter(|s| s.starts_with("https://"))
        .unwrap_or("https://messengerg2c655.iranlms.ir");

    match call_signed_raw(api_url, token, pem, method, input.clone()) {
        Ok(val) => Ok(val),
        Err(err)
            if err.contains("NOT_REGISTERED")
                && method != "registerDevice"
                && !pem.is_empty() =>
        {
            if register_device_live(api_url, token, pem, "2135000000").is_ok() {
                if let Ok(retry_val) = call_signed_raw(api_url, token, pem, method, input) {
                    return Ok(retry_val);
                }
            }
            Err(
                "SESSION_NOT_REGISTERED: نشست روبیکا منقضی شده یا ثبت نشده است؛ لطفاً دوباره با شماره موبایل وارد شوید."
                    .to_string(),
            )
        }
        Err(err) if err.contains("NOT_REGISTERED") => Err(
            "SESSION_NOT_REGISTERED: نشست روبیکا منقضی شده یا ثبت نشده است؛ لطفاً دوباره با شماره موبایل وارد شوید."
                .to_string(),
        ),
        Err(err) => Err(err),
    }
}

fn format_rubika_time(v: &Value) -> String {
    let ts = v
        .as_i64()
        .or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok()))
        .unwrap_or(0);
    if ts <= 0 {
        return "اکنون".into();
    }
    Local
        .timestamp_opt(ts, 0)
        .single()
        .map(|dt| dt.format("%H:%M").to_string())
        .unwrap_or_else(|| "اکنون".into())
}

fn initials(title: &str) -> String {
    let chars: Vec<char> = title.chars().filter(|c| !c.is_whitespace()).collect();
    if chars.is_empty() { "ر".into() } else { chars.into_iter().take(2).collect() }
}

pub fn sync_dialogs(auth: &AuthState) -> Result<Vec<Dialog>, String> {
    let res = call_signed(auth, "getChats", json!({ "start_id": Value::Null }))?;
    let chats = res["data"]["chats"].as_array().cloned().unwrap_or_default();
    let mut out = Vec::new();
    for (idx, ch) in chats.iter().take(120).enumerate() {
        let guid = ch["object_guid"].as_str().unwrap_or("").to_string();
        if guid.is_empty() {
            continue;
        }
        let fn_ = ch["abs_object"]["first_name"].as_str().unwrap_or("").trim();
        let ln_ = ch["abs_object"]["last_name"].as_str().unwrap_or("").trim();
        let full = format!("{fn_} {ln_}").trim().to_string();
        let title = ch["abs_object"]["title"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .or_else(|| if full.is_empty() { None } else { Some(full) })
            .unwrap_or_else(|| "گفتگو".into());
        let obj_type = ch["abs_object"]["type"].as_str().unwrap_or("User");
        let category = match obj_type {
            "Group" => "group",
            "Channel" => "channel",
            "Bot" => "bot",
            _ => "private",
        };
        let last_msg = ch["last_message"]["text"]
            .as_str()
            .filter(|s| !s.is_empty())
            .unwrap_or("پیام / رسانه")
            .to_string();
        let colors = ["#6366F1", "#0EA5E9", "#10B981", "#F59E0B", "#EC4899"];
        out.push(Dialog {
            id: guid,
            title: title.clone(),
            subtitle: match category {
                "channel" => "کانال روبیکا".into(),
                "group" => "گروه روبیکا".into(),
                "bot" => "ربات روبیکا".into(),
                _ => "گفتگوی خصوصی روبیکا".into(),
            },
            category: category.into(),
            handle: String::new(),
            avatar_initials: initials(&title),
            avatar_hex: colors[idx % colors.len()].into(),
            last_message: last_msg,
            last_time: format_rubika_time(&ch["last_message"]["time"]),
            unread: ch["count_unseen"].as_u64().unwrap_or(0) as u32,
            pinned: ch["is_pinned"].as_bool().unwrap_or(false),
            favorite: false,
            muted: ch["is_mute"].as_bool().unwrap_or(false),
            verified: ch["abs_object"]["is_verified"].as_bool().unwrap_or(false),
            online: false,
            local_note: String::new(),
            messages: Vec::new(),
            deleted_archive: Vec::new(),
            ..Default::default()
        });
    }
    Ok(out)
}

pub fn load_history(auth: &AuthState, chat_id: &str) -> Result<Vec<Message>, String> {
    let res = call_signed(
        auth,
        "getMessages",
        json!({
            "object_guid": chat_id,
            "sort": "FromMax",
            "limit": 50
        }),
    )?;
    let arr = res["data"]["messages"].as_array().cloned().unwrap_or_default();
    let mut msgs: Vec<(i64, Message)> = arr
        .into_iter()
        .map(|m| {
            let ts = m["time"]
                .as_i64()
                .or_else(|| m["time"].as_str().and_then(|s| s.parse::<i64>().ok()))
                .unwrap_or(0);
            let outgoing = m["is_mine"].as_bool().unwrap_or(false);
            let txt = m["text"]
                .as_str()
                .filter(|s| !s.is_empty())
                .unwrap_or("📎 فایل / رسانه")
                .to_string();
            let id = m["message_id"]
                .as_str()
                .map(str::to_string)
                .or_else(|| m["message_id"].as_i64().map(|n| n.to_string()))
                .unwrap_or_else(|| format!("rk-{ts}"));
            (
                ts,
                Message {
                    id,
                    sender: if outgoing { "شما".into() } else { "مخاطب".into() },
                    text: txt,
                    time: format_rubika_time(&m["time"]),
                    outgoing,
                    read: true,
                    reply_to: None,
                    reactions: vec![],
                    bookmarked: false,
                    edited_previous: None,
                    views: None,
                    ..Default::default()
                },
            )
        })
        .collect();
    msgs.sort_by_key(|(ts, _)| *ts);
    Ok(msgs.into_iter().map(|(_, m)| m).collect())
}

pub fn send_text(auth: &AuthState, chat_id: &str, text: &str) -> Result<(), String> {
    let rnd: u64 = rand::random::<u32>() as u64 + 100_000;
    let _ = call_signed(
        auth,
        "sendMessage",
        json!({
            "object_guid": chat_id,
            "rnd": rnd,
            "text": text
        }),
    )?;
    Ok(())
}
