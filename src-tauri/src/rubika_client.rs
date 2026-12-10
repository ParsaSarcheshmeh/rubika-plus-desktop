use crate::privacy::PrivacyFirewall;
use crate::rubika_crypto::{
    change_auth_type, decrypt_oaep_auth, decrypt_payload, encrypt_payload, generate_rsa_pair,
    random_tmp_session, sign_data_enc,
};
use crate::storage::{self, StoredSession};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

const GET_DC_URL: &str = "https://getdcmess.iranlms.ir/";
const FALLBACK_API_URL: &str = "https://messengerg2c1.iranlms.ir";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReactionItem {
    pub emoji: String,
    pub count: u32,
    pub me: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub sender: String,
    pub text: String,
    pub time: String,
    pub outgoing: bool,
    pub status: String,
    pub reply_to: Option<String>,
    pub reactions: Vec<ReactionItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatDialog {
    pub id: String,
    pub title: String,
    pub category: String, // "private" | "group" | "channel" | "bot"
    pub avatar_initials: String,
    pub avatar_color: String,
    pub last_message: String,
    pub last_time: String,
    pub unread: u32,
    #[serde(default)]
    pub pinned: bool,
    pub verified: bool,
    pub online: bool,
    pub subtitle: String,
    pub messages: Vec<ChatMessage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthStepResponse {
    pub status: String, // "otp_sent" | "authenticated"
    pub phone_code_hash: Option<String>,
    pub tmp_session: Option<String>,
    pub display_name: Option<String>,
    pub message: String,
}

pub struct RubikaEngine {
    pub http: reqwest::Client,
    pub firewall: Arc<PrivacyFirewall>,
    pub session: Mutex<StoredSession>,
    pub dialogs: Mutex<Vec<ChatDialog>>,
    pub peer_names: Mutex<HashMap<String, String>>,
    pub last_msg_ids: Mutex<HashMap<String, String>>,
}

impl RubikaEngine {
    pub fn new(firewall: Arc<PrivacyFirewall>, session: StoredSession) -> Self {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(20))
            .user_agent("RubikaPrivacyDesktop/0.1")
            .build()
            .expect("Failed building HTTP client");

        firewall.set_ghost_mode(session.ghost_mode);
        firewall.set_strip_fingerprints(session.strip_fingerprints);

        Self {
            http,
            firewall,
            session: Mutex::new(session),
            dialogs: Mutex::new(Vec::new()),
            peer_names: Mutex::new(HashMap::new()),
            last_msg_ids: Mutex::new(HashMap::new()),
        }
    }

    fn client_meta() -> Value {
        json!({
            "app_name": "Main",
            "app_version": "4.4.34",
            "platform": "Web",
            "package": "web.rubika.ir",
            "lang_code": "fa"
        })
    }

    pub async fn discover_dcs(&self) -> Result<(String, Option<String>), String> {
        let url = self.firewall.check_url(GET_DC_URL)?;
        let body = json!({
            "api_version": "4",
            "client": Self::client_meta(),
            "method": "getDCs"
        });
        let resp = self
            .http
            .post(url)
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("خطا در دریافت سرورهای روبیکا: {e}"))?;
        let val: Value = resp.json().await.map_err(|e| e.to_string())?;
        let api_url = val["data"]["default_api_urls"]
            .as_array()
            .and_then(|a| a.first())
            .and_then(|v| v.as_str())
            .unwrap_or(FALLBACK_API_URL)
            .to_string();
        let sock_url = val["data"]["default_sockets"]
            .as_array()
            .and_then(|a| a.first())
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        Ok((api_url, sock_url))
    }

    async fn call_api(
        &self,
        method: &str,
        input: Value,
        tmp_session_override: Option<&str>,
    ) -> Result<Value, String> {
        match self
            .call_api_once(method, input.clone(), tmp_session_override)
            .await
        {
            Ok(val) => Ok(val),
            Err(err)
                if tmp_session_override.is_none()
                    && method != "registerDevice"
                    && err.contains("NOT_REGISTERED") =>
            {
                let _ = self.register_device().await;
                self.call_api_once(method, input, None).await
            }
            Err(err) => Err(err),
        }
    }

    async fn call_api_once(
        &self,
        method: &str,
        input: Value,
        tmp_session_override: Option<&str>,
    ) -> Result<Value, String> {
        self.firewall.check_method(method)?;

        let (api_url, auth, priv_pem) = {
            let mut s = self.session.lock().await;
            if s.api_url.is_none() {
                if let Ok((api, sock)) = self.discover_dcs().await {
                    s.api_url = Some(api);
                    s.socket_url = sock;
                }
            }
            (
                s.api_url
                    .clone()
                    .unwrap_or_else(|| FALLBACK_API_URL.to_string()),
                s.auth.clone(),
                s.private_key_pem.clone(),
            )
        };

        let url = self.firewall.check_url(&api_url)?;
        let inner = json!({
            "method": method,
            "input": input,
            "client": Self::client_meta()
        });
        let inner_str = serde_json::to_string(&inner).map_err(|e| e.to_string())?;

        let (envelope, key_for_decrypt) = if let Some(tmp) = tmp_session_override {
            let enc = encrypt_payload(&inner_str, tmp)?;
            (
                json!({
                    "api_version": "6",
                    "tmp_session": tmp,
                    "data_enc": enc
                }),
                tmp.to_string(),
            )
        } else {
            let auth_token = auth.ok_or_else(|| "نشست کاربری یافت نشد".to_string())?;
            let enc = encrypt_payload(&inner_str, &auth_token)?;
            let sig = if let Some(pem) = priv_pem.as_deref() {
                sign_data_enc(&enc, pem)?
            } else {
                String::new()
            };
            (
                json!({
                    "api_version": "6",
                    "auth": change_auth_type(&auth_token),
                    "data_enc": enc,
                    "sign": sig
                }),
                auth_token,
            )
        };

        let resp = self
            .http
            .post(url)
            .header("Content-Type", "application/json")
            .header("Origin", "https://web.rubika.ir")
            .header("Referer", "https://web.rubika.ir/")
            .json(&envelope)
            .send()
            .await
            .map_err(|e| format!("خطا در ارتباط با روبیکا: {e}"))?;

        let raw_json: Value = resp
            .json()
            .await
            .map_err(|e| format!("پاسخ نامعتبر از سرور روبیکا: {e}"))?;

        let parsed = if let Some(data_enc) = raw_json.get("data_enc").and_then(|v| v.as_str()) {
            let dec = decrypt_payload(data_enc, &key_for_decrypt)?;
            serde_json::from_str::<Value>(&dec).map_err(|e| e.to_string())?
        } else {
            raw_json
        };

        let status = parsed.get("status").and_then(|v| v.as_str()).unwrap_or("");
        if status != "OK" {
            let det = parsed
                .get("status_det")
                .and_then(|v| v.as_str())
                .unwrap_or("UNKNOWN_ERROR");
            return Err(format!("خطای سرور روبیکا: {status} ({det})"));
        }

        Ok(parsed)
    }

    pub async fn send_code(&self, phone_raw: &str) -> Result<AuthStepResponse, String> {
        let phone = normalize_ir_phone(phone_raw)?;
        let tmp = random_tmp_session();
        let res = self
            .call_api(
                "sendCode",
                json!({
                    "phone_number": phone,
                    "send_type": "SMS"
                }),
                Some(&tmp),
            )
            .await?;

        let hash = res["data"]["phone_code_hash"]
            .as_str()
            .unwrap_or("")
            .to_string();
        if hash.is_empty() {
            return Err("کد تایید از سرور روبیکا دریافت نشد".to_string());
        }

        Ok(AuthStepResponse {
            status: "otp_sent".to_string(),
            phone_code_hash: Some(hash),
            tmp_session: Some(tmp),
            display_name: None,
            message: "کد تایید پیامکی روبیکا ارسال شد.".to_string(),
        })
    }

    pub async fn sign_in(
        &self,
        phone_raw: &str,
        phone_code_hash: &str,
        phone_code: &str,
        tmp_session: &str,
    ) -> Result<AuthStepResponse, String> {
        let phone = normalize_ir_phone(phone_raw)?;
        let kp = generate_rsa_pair()?;

        let res = self
            .call_api(
                "signIn",
                json!({
                    "phone_number": phone,
                    "phone_code_hash": phone_code_hash.trim(),
                    "phone_code": phone_code.trim(),
                    "public_key": kp.public_key_b64_transformed
                }),
                Some(tmp_session),
            )
            .await?;

        let enc_auth = res["data"]["auth"]
            .as_str()
            .ok_or_else(|| "توکن نشست در پاسخ ورود یافت نشد".to_string())?;
        let auth = decrypt_oaep_auth(enc_auth, &kp.private_key_pem)?;
        let first_name = res["data"]["user"]["first_name"]
            .as_str()
            .unwrap_or("کاربر روبیکا")
            .to_string();
        let user_guid = res["data"]["user"]["user_guid"]
            .as_str()
            .unwrap_or("")
            .to_string();

        {
            let mut s = self.session.lock().await;
            s.mode = "user".to_string();
            s.phone = phone;
            s.auth = Some(auth);
            s.private_key_pem = Some(kp.private_key_pem);
            s.display_name = Some(first_name.clone());
            s.user_guid = Some(user_guid);
            storage::save_session(&s)?;
        }

        let _ = self.register_device().await;
        let _ = self.fetch_chats().await;

        Ok(AuthStepResponse {
            status: "authenticated".to_string(),
            phone_code_hash: None,
            tmp_session: None,
            display_name: Some(first_name),
            message: "ورود امن به روبیکا انجام شد.".to_string(),
        })
    }

    pub async fn register_device(&self) -> Result<(), String> {
        let device_hash = {
            let s = self.session.lock().await;
            s.device_hash_hex.clone()
        };
        let _ = self
            .call_api_once(
                "registerDevice",
                json!({
                    "token_type": "Web",
                    "token": "",
                    "app_version": "WB_4.4.34",
                    "lang_code": "fa",
                    "system_version": "Linux",
                    "device_model": "Rubika Privacy Desktop",
                    "device_hash": device_hash
                }),
                None,
            )
            .await?;
        Ok(())
    }

    pub async fn fetch_chats(&self) -> Result<Vec<ChatDialog>, String> {
        let mode = self.session.lock().await.mode.clone();
        if mode == "preview" {
            let list = self.dialogs.lock().await.clone();
            return Ok(if list.is_empty() {
                build_rubika_preview_dialogs()
            } else {
                list
            });
        }
        if mode != "user" {
            return Ok(Vec::new());
        }

        let res = self
            .call_api("getChats", json!({ "start_id": Value::Null }), None)
            .await?;
        let chats = res["data"]["chats"]
            .as_array()
            .cloned()
            .unwrap_or_default();

        let (existing_msgs, existing_pinned): (HashMap<String, Vec<ChatMessage>>, HashMap<String, bool>) = {
            let prev = self.dialogs.lock().await;
            (
                prev.iter().map(|d| (d.id.clone(), d.messages.clone())).collect(),
                prev.iter().map(|d| (d.id.clone(), d.pinned)).collect(),
            )
        };

        let mut mapped = Vec::new();
        {
            let mut pnames = self.peer_names.lock().await;
            let mut lmids = self.last_msg_ids.lock().await;

            for ch in chats.iter().take(60) {
                let guid = ch["object_guid"].as_str().unwrap_or("").to_string();
                if guid.is_empty() {
                    continue;
                }
                let first_name = ch["abs_object"]["first_name"].as_str().unwrap_or("").trim();
                let last_name = ch["abs_object"]["last_name"].as_str().unwrap_or("").trim();
                let full_name = format!("{first_name} {last_name}").trim().to_string();
                let title = ch["abs_object"]["title"]
                    .as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .or_else(|| if full_name.is_empty() { None } else { Some(full_name) })
                    .unwrap_or_else(|| "گفتگو".to_string());

                pnames.insert(guid.clone(), title.clone());
                if let Some(lm_id) = val_as_id(&ch["last_message"]["message_id"])
                    .or_else(|| val_as_id(&ch["last_message_id"]))
                {
                    lmids.insert(guid.clone(), lm_id);
                }

                let obj_type = ch["abs_object"]["type"].as_str().unwrap_or("User");
                let category = match obj_type {
                    "Group" => "group",
                    "Channel" => "channel",
                    "Bot" => "bot",
                    _ => "private",
                }
                .to_string();
                let last_msg = extract_rubika_message_text(&ch["last_message"]);
                let last_time = format_rubika_time(&ch["last_message"]["time"])
                    .or_else(|| format_rubika_time(&ch["time"]))
                    .unwrap_or_else(|| "اکنون".to_string());
                let unread = ch["count_unread"].as_u64().unwrap_or(0) as u32;
                let is_pinned = ch["is_pinned"].as_bool().unwrap_or(false)
                    || *existing_pinned.get(&guid).unwrap_or(&false);

                mapped.push(ChatDialog {
                    id: guid.clone(),
                    title: title.clone(),
                    category,
                    avatar_initials: rubika_initials(&title),
                    avatar_color: "#1E88E5".to_string(),
                    last_message: last_msg,
                    last_time,
                    unread,
                    pinned: is_pinned,
                    verified: ch["abs_object"]["is_verified"].as_bool().unwrap_or(false),
                    online: false,
                    subtitle: "روبیکا".to_string(),
                    messages: existing_msgs.get(&guid).cloned().unwrap_or_default(),
                });
            }
        }

        let mut d = self.dialogs.lock().await;
        *d = mapped.clone();
        Ok(mapped)
    }

    pub async fn fetch_messages(&self, object_guid: &str) -> Result<Vec<ChatMessage>, String> {
        let mode = self.session.lock().await.mode.clone();
        if mode != "user" {
            let dialogs = self.dialogs.lock().await;
            return Ok(dialogs
                .iter()
                .find(|d| d.id == object_guid)
                .map(|d| d.messages.clone())
                .unwrap_or_default());
        }

        let mut res = self
            .call_api(
                "getMessages",
                json!({
                    "object_guid": object_guid,
                    "sort": "FromMax",
                    "limit": 50
                }),
                None,
            )
            .await?;

        let mut msgs_arr = res["data"]["messages"]
            .as_array()
            .cloned()
            .unwrap_or_default();

        if msgs_arr.is_empty() {
            let last_mid = self.last_msg_ids.lock().await.get(object_guid).cloned();
            if let Some(mid) = last_mid {
                if let Ok(int_res) = self
                    .call_api(
                        "getMessagesInterval",
                        json!({
                            "object_guid": object_guid,
                            "middle_message_id": mid
                        }),
                        None,
                    )
                    .await
                {
                    let alt = int_res["data"]["messages"]
                        .as_array()
                        .cloned()
                        .unwrap_or_default();
                    if !alt.is_empty() {
                        res = int_res;
                        msgs_arr = alt;
                    }
                }
            }
        }

        let _ = &res;
        let my_guid = self.session.lock().await.user_guid.clone().unwrap_or_default();
        let pnames = self.peer_names.lock().await;

        let mut items: Vec<(i64, ChatMessage)> = msgs_arr
            .iter()
            .enumerate()
            .map(|(idx, m)| {
                let id_str = val_as_id(&m["message_id"])
                    .unwrap_or_else(|| format!("msg-{idx}"));
                let sort_key = m["time"]
                    .as_i64()
                    .or_else(|| m["time"].as_str().and_then(|s| s.parse::<i64>().ok()))
                    .or_else(|| id_str.parse::<i64>().ok())
                    .unwrap_or(idx as i64);
                let author = m["author_object_guid"].as_str().unwrap_or("").to_string();
                let outgoing = (!my_guid.is_empty() && author == my_guid)
                    || m["is_mine"].as_bool().unwrap_or(false);
                let sender = if outgoing {
                    "شما".to_string()
                } else {
                    m["author_title"]
                        .as_str()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string)
                        .or_else(|| pnames.get(&author).cloned())
                        .unwrap_or_else(|| "کاربر".to_string())
                };
                let time = format_rubika_time(&m["time"]).unwrap_or_else(|| "اکنون".to_string());
                let text = extract_rubika_message_text(m);
                let reply_to = val_as_id(&m["reply_to_message_id"]).map(|rid| format!("پاسخ به #{rid}"));

                (
                    sort_key,
                    ChatMessage {
                        id: id_str,
                        sender,
                        text,
                        time,
                        outgoing,
                        status: "read".to_string(),
                        reply_to,
                        reactions: vec![],
                    },
                )
            })
            .collect();

        items.sort_by_key(|(k, _)| *k);
        let mut list: Vec<ChatMessage> = items.into_iter().map(|(_, msg)| msg).collect();

        // Notice Ghost Mode: intentionally only call seenChats if Ghost Mode is OFF
        if !self.firewall.is_ghost_mode() {
            if let Some(last_id) = list.last().map(|m| m.id.clone()) {
                let _ = self
                    .call_api(
                        "seenChats",
                        json!({ "seen_list": { object_guid: last_id } }),
                        None,
                    )
                    .await;
            }
        } else {
            let _ = self.firewall.check_method("seenChats");
        }

        let mut dialogs = self.dialogs.lock().await;
        if let Some(chat) = dialogs.iter_mut().find(|d| d.id == object_guid) {
            chat.messages = list.clone();
        }
        Ok(std::mem::take(&mut list))
    }

    pub async fn send_message(
        &self,
        object_guid: &str,
        text: &str,
        reply_to: Option<String>,
    ) -> Result<ChatMessage, String> {
        let mode = self.session.lock().await.mode.clone();
        if mode == "user" {
            let rnd: u64 = rand::random::<u32>() as u64 + 100_000;
            self.call_api(
                "sendMessage",
                json!({
                    "object_guid": object_guid,
                    "rnd": rnd,
                    "text": text
                }),
                None,
            )
            .await?;
        }

        let msg = ChatMessage {
            id: format!("rm-{}", chrono::Utc::now().timestamp_millis()),
            sender: "شما".to_string(),
            text: text.to_string(),
            time: chrono::Local::now().format("%H:%M").to_string(),
            outgoing: true,
            status: "delivered".to_string(),
            reply_to,
            reactions: vec![],
        };

        let mut dialogs = self.dialogs.lock().await;
        if let Some(chat) = dialogs.iter_mut().find(|d| d.id == object_guid) {
            chat.messages.push(msg.clone());
            chat.last_message = text.to_string();
            chat.last_time = msg.time.clone();
        }
        Ok(msg)
    }

    pub async fn enter_preview_mode(&self) -> Result<Vec<ChatDialog>, String> {
        {
            let mut s = self.session.lock().await;
            s.mode = "preview".to_string();
            s.display_name = Some("پیش‌نمایش امن روبیکا".to_string());
            storage::save_session(&s)?;
        }
        let sample = build_rubika_preview_dialogs();
        *self.dialogs.lock().await = sample.clone();
        Ok(sample)
    }
}

fn val_as_id(v: &Value) -> Option<String> {
    v.as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| v.as_i64().map(|n| n.to_string()))
        .or_else(|| v.as_u64().map(|n| n.to_string()))
}

fn format_rubika_time(v: &Value) -> Option<String> {
    let ts = v
        .as_i64()
        .or_else(|| v.as_str().and_then(|s| s.trim().parse::<i64>().ok()))?;
    if ts <= 0 {
        return None;
    }
    let secs = if ts > 1_000_000_000_000 { ts / 1000 } else { ts };
    chrono::DateTime::from_timestamp(secs, 0)
        .map(|dt| dt.with_timezone(&chrono::Local).format("%H:%M").to_string())
}

fn rubika_initials(title: &str) -> String {
    let words: Vec<&str> = title.split_whitespace().filter(|w| !w.is_empty()).collect();
    if words.len() >= 2 {
        let a = words[0].chars().next().unwrap_or('ر');
        let b = words[1].chars().next().unwrap_or(' ');
        format!("{a} {b}").trim().to_string()
    } else {
        title
            .chars()
            .next()
            .map(|c| c.to_string())
            .unwrap_or_else(|| "ر".to_string())
    }
}

fn extract_rubika_message_text(m: &Value) -> String {
    if let Some(txt) = m["text"].as_str().map(str::trim).filter(|s| !s.is_empty()) {
        return txt.to_string();
    }
    if !m["sticker"].is_null() {
        return "🎨 استیکر".to_string();
    }
    if !m["poll"].is_null() {
        let q = m["poll"]["question"].as_str().unwrap_or("").trim();
        return if q.is_empty() {
            "📊 نظرسنجی".to_string()
        } else {
            format!("📊 نظرسنجی: {q}")
        };
    }
    if let Some(fi) = m.get("file_inline").filter(|v| !v.is_null()) {
        let kind = fi["type"].as_str().unwrap_or("");
        let name = fi["file_name"].as_str().unwrap_or("").trim();
        return match kind {
            "Image" => "📷 تصویر".to_string(),
            "Video" => "🎬 ویدیو".to_string(),
            "Voice" => "🎤 پیام صوتی".to_string(),
            "Music" => "🎵 فایل صوتی".to_string(),
            "Gif" => "🎞️ گیف".to_string(),
            _ if !name.is_empty() => format!("📎 {name}"),
            _ => "📎 فایل ضمیمه".to_string(),
        };
    }
    if !m["event_data"].is_null() {
        return "ℹ️ رویداد گفتگو".to_string();
    }
    if !m["location"].is_null() {
        return "📍 موقعیت مکانی".to_string();
    }
    "💬 پیام".to_string()
}

pub fn normalize_ir_phone(input: &str) -> Result<String, String> {
    let digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.starts_with("98") && digits.len() == 12 {
        Ok(digits)
    } else if digits.starts_with("09") && digits.len() == 11 {
        Ok(format!("98{}", &digits[1..]))
    } else if digits.starts_with('9') && digits.len() == 10 {
        Ok(format!("98{digits}"))
    } else {
        Err("شماره موبایل را به شکل 09123456789 وارد کنید".to_string())
    }
}

fn build_rubika_preview_dialogs() -> Vec<ChatDialog> {
    vec![
        ChatDialog {
            id: "saved".to_string(),
            title: "پیام‌های ذخیره‌شده".to_string(),
            category: "private".to_string(),
            avatar_initials: "ذ".to_string(),
            avatar_color: "#1E88E5".to_string(),
            last_message: "فضای ابری رمزنگاری‌شده شخصی".to_string(),
            last_time: "۱۵:۱۰".to_string(),
            unread: 0,
            pinned: true,
            verified: true,
            online: true,
            subtitle: "فضای ابری روبیکا".to_string(),
            messages: vec![ChatMessage {
                id: "r1".to_string(),
                sender: "شما".to_string(),
                text: "کلاینت دسکتاپ روبیکا با پروتکل MessengerGo v6 (AES-256-CBC + RSA-OAEP) و مسدودسازی کامل ردیاب‌ها آماده است.".to_string(),
                time: "۱۵:۱۰".to_string(),
                outgoing: true,
                status: "read".to_string(),
                reply_to: None,
                reactions: vec![ReactionItem { emoji: "💙".to_string(), count: 1, me: true }],
            }],
        },
        ChatDialog {
            id: "ch-rubika".to_string(),
            title: "کانال رسمی روبیکا".to_string(),
            category: "channel".to_string(),
            avatar_initials: "رب".to_string(),
            avatar_color: "#00BFA5".to_string(),
            last_message: "نسخه جدید پیام‌رسان و سرویس‌های روبینو".to_string(),
            last_time: "۱۴:۰۵".to_string(),
            unread: 4,
            pinned: false,
            verified: true,
            online: false,
            subtitle: "۱.۲ میلیون دنبال‌کننده".to_string(),
            messages: vec![ChatMessage {
                id: "rc1".to_string(),
                sender: "کانال رسمی روبیکا".to_string(),
                text: "در کلاینت غیررسمی دسکتاپ، علاوه بر سرعت بالای هسته Rust، درخواست‌های تبلیغاتی و گزارش‌های خطای Sentry مسدود می‌شوند.".to_string(),
                time: "۱۴:۰۵".to_string(),
                outgoing: false,
                status: "read".to_string(),
                reply_to: None,
                reactions: vec![ReactionItem { emoji: "🔥".to_string(), count: 310, me: true }],
            }],
        },
        ChatDialog {
            id: "grp-design".to_string(),
            title: "طراحی رابط و موشن".to_string(),
            category: "group".to_string(),
            avatar_initials: "طم".to_string(),
            avatar_color: "#5E35B1".to_string(),
            last_message: "مهسا: انیمیشن اسپرینگ چت‌باکس فوق‌العاده نرم شده!".to_string(),
            last_time: "۱۲:۴۰".to_string(),
            unread: 2,
            pinned: false,
            verified: false,
            online: true,
            subtitle: "۳۴۰ عضو • ۱۸ آنلاین".to_string(),
            messages: vec![ChatMessage {
                id: "rg1".to_string(),
                sender: "مهسا".to_string(),
                text: "مهسا: انیمیشن اسپرینگ چت‌باکس فوق‌العاده نرم شده و حالت روح تیک خواندن رو ارسال نمی‌کنه.".to_string(),
                time: "۱۲:۴۰".to_string(),
                outgoing: false,
                status: "read".to_string(),
                reply_to: None,
                reactions: vec![ReactionItem { emoji: "✨".to_string(), count: 14, me: false }],
            }],
        },
        ChatDialog {
            id: "dm-amir".to_string(),
            title: "امیرحسین رضایی".to_string(),
            category: "private".to_string(),
            avatar_initials: "ار".to_string(),
            avatar_color: "#00897B".to_string(),
            last_message: "کلیدهای AES و امضای RSA بدون مشکل روی سرور تست شد".to_string(),
            last_time: "دیروز".to_string(),
            unread: 0,
            pinned: false,
            verified: false,
            online: true,
            subtitle: "آنلاین".to_string(),
            messages: vec![ChatMessage {
                id: "rd1".to_string(),
                sender: "امیرحسین رضایی".to_string(),
                text: "کلیدهای AES و امضای RSA بدون مشکل روی سرور تست شد. خروجی خیلی سریع و سبک هست.".to_string(),
                time: "دیروز".to_string(),
                outgoing: false,
                status: "read".to_string(),
                reply_to: None,
                reactions: vec![],
            }],
        },
    ]
}
