use crate::privacy::PrivacyFirewall;
use crate::rubika_crypto::{
    change_auth_type, decrypt_oaep_auth, decrypt_payload, encrypt_payload, generate_rsa_pair,
    random_tmp_session, sign_data_enc,
};
use crate::storage::{self, StoredSession};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

const GET_DC_URL: &str = "https://getdcmess.iranlms.ir/";
const FALLBACK_API_URL: &str = "https://messengerg2c1.iranlms.ir";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaAttachment {
    pub kind: String, // "photo" | "video" | "voice" | "audio" | "gif" | "sticker" | "document"
    pub file_id: String,
    pub access_hash: String,
    pub storage_version: Option<i32>, // Rubika dc_id
    pub file_size: i64,
    pub file_name: String,
    pub mime_type: String,
    pub thumb_data_url: Option<String>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub duration_secs: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaPayload {
    pub data_url: String,
    pub mime_type: String,
    pub byte_len: usize,
}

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
    #[serde(default)]
    pub is_voice: bool,
    #[serde(default)]
    pub voice_duration: Option<String>,
    #[serde(default)]
    pub media: Option<MediaAttachment>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatDialog {
    pub id: String,
    pub title: String,
    pub category: String, // "private" | "group" | "channel" | "bot"
    pub avatar_initials: String,
    pub avatar_color: String,
    #[serde(default)]
    pub avatar_file_id: Option<String>,
    #[serde(default)]
    pub avatar_access_hash: Option<String>,
    #[serde(default)]
    pub avatar_storage_version: Option<i32>,
    #[serde(default)]
    pub handle: Option<String>,
    #[serde(default)]
    pub is_official: bool,
    #[serde(default)]
    pub is_bot: bool,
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
    pub storages: Mutex<HashMap<String, String>>,
    pub api_urls: Mutex<Vec<String>>,
}

fn format_rubika_status_det(status: &str, det: &str) -> String {
    match det {
        "INVALID_AUTH" => "نشست روبیکا منقضی یا نامعتبر شده است؛ لطفاً دوباره وارد شوید (INVALID_AUTH)".to_string(),
        "NOT_REGISTERED" => "دستگاه هنوز در روبیکا ثبت نشده است (NOT_REGISTERED)".to_string(),
        "TOO_REQUESTS" => "تعداد درخواست‌ها بیش از حد مجاز است؛ چند لحظه بعد تلاش کنید (TOO_REQUESTS)".to_string(),
        "CODE_IS_USED" => "این کد تأیید قبلاً استفاده شده است؛ کد جدید درخواست کنید (CODE_IS_USED)".to_string(),
        "CODE_IS_EXPIRED" => "کد تأیید منقضی شده است؛ دوباره کد بگیرید (CODE_IS_EXPIRED)".to_string(),
        "CODE_IS_INVALID" => "کد تأیید واردشده نادرست است (CODE_IS_INVALID)".to_string(),
        "INVALID_INPUT" => "اطلاعات ارسالی نامعتبر است (INVALID_INPUT)".to_string(),
        "SERVER_ERROR" => "خطای موقت سرور روبیکا؛ لطفاً دوباره تلاش کنید (SERVER_ERROR)".to_string(),
        _ => format!("خطای سرور روبیکا: {status} ({det})"),
    }
}

fn sanitize_http_error_body(status: reqwest::StatusCode, body: &[u8]) -> String {
    let code = status.as_u16();
    if let Ok(val) = serde_json::from_slice::<Value>(body) {
        let st = val.get("status").and_then(|v| v.as_str()).unwrap_or("");
        let det = val.get("status_det").and_then(|v| v.as_str()).unwrap_or("");
        if !det.is_empty() {
            return format!("خطای HTTP {code} — {}", format_rubika_status_det(st, det));
        }
        if !st.is_empty() {
            return format!("خطای HTTP {code} از سرور روبیکا ({st})");
        }
    }
    let text = String::from_utf8_lossy(body);
    let trimmed = text.trim();
    if trimmed.contains('<') && trimmed.contains('>') {
        // Strip HTML tags returned by IIS/HTTPAPI error pages cleanly
        let mut plain = String::new();
        let mut in_tag = false;
        for ch in trimmed.chars() {
            match ch {
                '<' => in_tag = true,
                '>' => {
                    in_tag = false;
                    plain.push(' ');
                }
                _ if !in_tag => plain.push(ch),
                _ => {}
            }
        }
        let compact: String = plain.split_whitespace().collect::<Vec<_>>().join(" ");
        let short: String = compact.chars().take(120).collect();
        if !short.is_empty() {
            return format!("خطای HTTP {code} از سرور روبیکا ({short})");
        }
    }
    if code == 411 {
        return "خطای HTTP 411 (Length Required) از سرور روبیکا".to_string();
    }
    format!("خطای HTTP {code} از سرور روبیکا")
}

impl RubikaEngine {
    pub fn new(firewall: Arc<PrivacyFirewall>, session: StoredSession) -> Self {
        let http = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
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
            storages: Mutex::new(HashMap::new()),
            api_urls: Mutex::new(Vec::new()),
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
        let body_bytes = serde_json::to_vec(&body).map_err(|e| e.to_string())?;
        let resp = self
            .http
            .post(url)
            .header("Content-Type", "application/json")
            .header("Content-Length", body_bytes.len().to_string())
            .body(body_bytes)
            .send()
            .await
            .map_err(|e| format!("خطا در دریافت سرورهای روبیکا: {e}"))?;
        let http_status = resp.status();
        if !http_status.is_success() {
            let err_bytes = resp.bytes().await.unwrap_or_default();
            return Err(sanitize_http_error_body(http_status, &err_bytes));
        }
        let val: Value = resp
            .json()
            .await
            .map_err(|e| format!("پاسخ نامعتبر getDCs روبیکا: {e}"))?;
        if let Some(st_map) = val["data"]["storages"].as_object() {
            let mut st = self.storages.lock().await;
            for (k, v) in st_map {
                if let Some(u) = v.as_str() {
                    st.insert(k.clone(), u.to_string());
                }
            }
        }
        let urls_vec: Vec<String> = val["data"]["default_api_urls"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default();
        if !urls_vec.is_empty() {
            *self.api_urls.lock().await = urls_vec.clone();
        }
        let api_url = urls_vec
            .first()
            .cloned()
            .unwrap_or_else(|| FALLBACK_API_URL.to_string());
        let sock_url = val["data"]["default_sockets"]
            .as_array()
            .and_then(|a| a.first())
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        Ok((api_url, sock_url))
    }

    async fn rotate_api_url(&self, failed_url: Option<&str>) -> Option<String> {
        let mut urls = self.api_urls.lock().await;
        if urls.is_empty() {
            drop(urls);
            if let Ok((api, sock)) = self.discover_dcs().await {
                let urls_after = self.api_urls.lock().await;
                let next = urls_after
                    .iter()
                    .find(|u| failed_url.map_or(true, |f| u.as_str() != f))
                    .cloned()
                    .unwrap_or(api);
                let mut s = self.session.lock().await;
                s.api_url = Some(next.clone());
                s.socket_url = sock;
                return Some(next);
            }
            return None;
        }
        if urls.len() > 1 {
            let first = urls.remove(0);
            urls.push(first);
        }
        let next = urls
            .iter()
            .find(|u| failed_url.map_or(true, |f| u.as_str() != f))
            .cloned()
            .or_else(|| urls.first().cloned());
        if let Some(ref u) = next {
            let mut s = self.session.lock().await;
            s.api_url = Some(u.clone());
        }
        next
    }

    pub async fn get_storage_url(&self, dc_id: &str) -> Result<String, String> {
        if let Some(found) = self.storages.lock().await.get(dc_id).cloned() {
            let checked = self.firewall.check_url(&found)?;
            return Ok(checked.to_string());
        }
        let _ = self.discover_dcs().await;
        if let Some(found) = self.storages.lock().await.get(dc_id).cloned() {
            let checked = self.firewall.check_url(&found)?;
            return Ok(checked.to_string());
        }
        let fallback = match dc_id {
            "" | "1" => "https://messanger.iranlms.ir/GetFile.ashx".to_string(),
            "31" => "https://botupload1.rubika.ir/GetFile.ashx".to_string(),
            "32" => "https://pubup1.rubika.ir/GetFile.ashx".to_string(),
            other => {
                if let Ok(num) = other.parse::<u32>() {
                    if num >= 200 {
                        format!("https://messenger{num}.iranlms.ir/GetFile.ashx")
                    } else {
                        format!("https://messanger{num}.iranlms.ir/GetFile.ashx")
                    }
                } else {
                    "https://messanger.iranlms.ir/GetFile.ashx".to_string()
                }
            }
        };
        let checked = self.firewall.check_url(&fallback)?;
        Ok(checked.to_string())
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
            Err(err)
                if err.contains("HTTP 5")
                    || err.contains("HTTP 4")
                    || err.contains("خطا در ارتباط با روبیکا") =>
            {
                let prev_url = self.session.lock().await.api_url.clone();
                let _ = self.rotate_api_url(prev_url.as_deref()).await;
                self.call_api_once(method, input, tmp_session_override).await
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

        let envelope_bytes = serde_json::to_vec(&envelope).map_err(|e| e.to_string())?;
        let resp = self
            .http
            .post(url)
            .header("Content-Type", "application/json")
            .header("Content-Length", envelope_bytes.len().to_string())
            .header("Origin", "https://web.rubika.ir")
            .header("Referer", "https://web.rubika.ir/")
            .body(envelope_bytes)
            .send()
            .await
            .map_err(|e| format!("خطا در ارتباط با روبیکا: {e}"))?;

        let http_status = resp.status();
        if !http_status.is_success() {
            let err_bytes = resp.bytes().await.unwrap_or_default();
            return Err(sanitize_http_error_body(http_status, &err_bytes));
        }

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
            return Err(format_rubika_status_det(status, det));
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

            for ch in chats.iter().take(200) {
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
                let is_bot = obj_type == "Bot" || category == "bot";
                let verified = ch["abs_object"]["is_verified"].as_bool().unwrap_or(false);
                let is_official = verified
                    && (is_bot
                        || title.contains("روبیکا")
                        || guid.eq_ignore_ascii_case("u0"));
                let handle = ch["abs_object"]["username"]
                    .as_str()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string);

                let (avatar_file_id, avatar_access_hash, avatar_storage_version) =
                    extract_rubika_avatar(ch);

                let now_ts = chrono::Utc::now().timestamp();
                let online_ts = val_as_i64(&ch["abs_object"]["online_time"]).unwrap_or(0);
                let online = ch["abs_object"]["last_online"]
                    .as_str()
                    .map(|s| s.eq_ignore_ascii_case("online"))
                    .unwrap_or(false)
                    || (online_ts > 0 && (now_ts - online_ts).abs() < 300);

                let subtitle = if online {
                    "آنلاین".to_string()
                } else if let Some(ref h) = handle {
                    format!("@{h}")
                } else if is_bot {
                    "ربات روبیکا".to_string()
                } else {
                    match category.as_str() {
                        "channel" => "کانال روبیکا".to_string(),
                        "group" => "گروه روبیکا".to_string(),
                        _ => "روبیکا".to_string(),
                    }
                };

                let last_msg = extract_rubika_last_preview(&ch["last_message"]);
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
                    avatar_file_id,
                    avatar_access_hash,
                    avatar_storage_version,
                    handle,
                    is_official,
                    is_bot,
                    last_message: last_msg,
                    last_time,
                    unread,
                    pinned: is_pinned,
                    verified,
                    online,
                    subtitle,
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
            .map(|(idx, m)| parse_rubika_message(m, &pnames, &my_guid, idx))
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
        let mut final_messages = list.clone();
        if let Some(chat) = dialogs.iter_mut().find(|d| d.id == object_guid) {
            if !chat.messages.is_empty() {
                let newer_ids: std::collections::HashSet<String> =
                    list.iter().map(|m| m.id.clone()).collect();
                let mut merged: Vec<ChatMessage> = chat
                    .messages
                    .iter()
                    .filter(|m| !newer_ids.contains(&m.id))
                    .cloned()
                    .collect();
                merged.extend(list);
                final_messages = merged;
            }
            chat.messages = final_messages.clone();
        }
        Ok(final_messages)
    }

    pub async fn load_older_messages(&self, object_guid: &str) -> Result<Vec<ChatMessage>, String> {
        let mode = self.session.lock().await.mode.clone();
        let existing = {
            let dialogs = self.dialogs.lock().await;
            dialogs
                .iter()
                .find(|d| d.id == object_guid)
                .map(|d| d.messages.clone())
                .unwrap_or_default()
        };
        if mode != "user" || existing.is_empty() {
            return Ok(existing);
        }

        let oldest_id_str = existing[0].id.clone();
        let max_id_val: Value = if let Ok(n) = oldest_id_str.parse::<i64>() {
            json!((n - 1).max(0).to_string())
        } else {
            json!(oldest_id_str)
        };

        let res = self
            .call_api(
                "getMessages",
                json!({
                    "object_guid": object_guid,
                    "sort": "FromMax",
                    "max_id": max_id_val,
                    "limit": 50
                }),
                None,
            )
            .await?;

        let msgs_arr = res["data"]["messages"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        if msgs_arr.is_empty() {
            return Ok(existing);
        }

        let my_guid = self.session.lock().await.user_guid.clone().unwrap_or_default();
        let pnames = self.peer_names.lock().await;
        let mut items: Vec<(i64, ChatMessage)> = msgs_arr
            .iter()
            .enumerate()
            .map(|(idx, m)| parse_rubika_message(m, &pnames, &my_guid, idx))
            .collect();
        items.sort_by_key(|(k, _)| *k);
        let older_batch: Vec<ChatMessage> = items.into_iter().map(|(_, msg)| msg).collect();

        let older_ids: std::collections::HashSet<String> =
            older_batch.iter().map(|m| m.id.clone()).collect();
        let mut combined = older_batch;
        for m in existing {
            if !older_ids.contains(&m.id) {
                combined.push(m);
            }
        }

        let mut dialogs = self.dialogs.lock().await;
        if let Some(chat) = dialogs.iter_mut().find(|d| d.id == object_guid) {
            chat.messages = combined.clone();
        }
        Ok(combined)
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
            is_voice: false,
            voice_duration: None,
            media: None,
        };

        let mut dialogs = self.dialogs.lock().await;
        if let Some(chat) = dialogs.iter_mut().find(|d| d.id == object_guid) {
            chat.messages.push(msg.clone());
            chat.last_message = text.to_string();
            chat.last_time = msg.time.clone();
        }
        Ok(msg)
    }

    pub async fn download_rubika_file_bytes(
        &self,
        file_id: &str,
        access_hash_rec: &str,
        dc_id_opt: Option<i32>,
        known_size: i64,
        max_bytes: usize,
    ) -> Result<(Vec<u8>, String), String> {
        let safe_fid: String = file_id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        let dc_id = dc_id_opt.unwrap_or(1);
        let cache_key = format!("rb_{safe_fid}_{dc_id}.bin");
        if let Ok(cache_dir) = storage::media_cache_dir() {
            let path = cache_dir.join(&cache_key);
            if let Ok(cached) = std::fs::read(&path) {
                if !cached.is_empty() {
                    let mime = detect_mime(&cached);
                    return Ok((cached, mime));
                }
            }
        }

        let auth = {
            let s = self.session.lock().await;
            s.auth
                .clone()
                .ok_or_else(|| "نشست روبیکا برای دانلود فایل یافت نشد".to_string())?
        };
        let mut url = self.get_storage_url(&dc_id.to_string()).await?;
        let chunk_size: usize = 262_144;
        let mut out: Vec<u8> = Vec::new();
        let mut offset: usize = 0;
        let mut total_len: Option<usize> = if known_size > 0 {
            Some(known_size as usize)
        } else {
            None
        };
        let mut use_transformed_auth = false;
        let mut retried_dc_refresh = false;

        loop {
            if out.len() >= max_bytes {
                break;
            }
            let target_end = match total_len {
                Some(tot) if tot > 0 => (offset + chunk_size - 1).min(tot.saturating_sub(1)),
                _ => offset + chunk_size - 1,
            };
            if let Some(tot) = total_len {
                if tot > 0 && offset >= tot {
                    break;
                }
            }
            let req_len = target_end.saturating_sub(offset) + 1;
            let auth_hdr = if use_transformed_auth {
                change_auth_type(&auth)
            } else {
                auth.clone()
            };

            let resp = self
                .http
                .post(&url)
                .header("access-hash-rec", access_hash_rec)
                .header("auth", auth_hdr)
                .header("file-id", file_id)
                .header("start-index", offset.to_string())
                .header("last-index", target_end.to_string())
                .header("Content-Type", "text/plain")
                .header("Content-Length", "0")
                .header("Origin", "https://web.rubika.ir")
                .header("Referer", "https://web.rubika.ir/")
                .body(Vec::<u8>::new())
                .send()
                .await
                .map_err(|e| format!("خطا در دانلود از CDN روبیکا: {e}"))?;

            let status = resp.status();
            let hdr_total = resp
                .headers()
                .get("total_length")
                .or_else(|| resp.headers().get("total-length"))
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.trim().parse::<usize>().ok());

            let chunk = resp
                .bytes()
                .await
                .map_err(|e| format!("خطا در خواندن بایت‌های فایل: {e}"))?;

            let json_err_status = if chunk.starts_with(b"{") {
                serde_json::from_slice::<Value>(&chunk).ok().and_then(|v| {
                    let st = v["status"].as_str()?;
                    if st != "OK" {
                        Some(
                            v["status_det"]
                                .as_str()
                                .unwrap_or(st)
                                .to_string(),
                        )
                    } else {
                        None
                    }
                })
            } else {
                None
            };

            if !status.is_success() || json_err_status.is_some() {
                if offset == 0 && !use_transformed_auth {
                    use_transformed_auth = true;
                    continue;
                }
                if offset == 0 && !retried_dc_refresh {
                    retried_dc_refresh = true;
                    if self.discover_dcs().await.is_ok() {
                        if let Ok(fresh_url) = self.get_storage_url(&dc_id.to_string()).await {
                            if fresh_url != url {
                                url = fresh_url;
                                continue;
                            }
                        }
                    }
                }
                if let Some(det) = json_err_status {
                    return Err(format_rubika_status_det("ERROR", &det));
                }
                return Err(sanitize_http_error_body(status, &chunk));
            }

            if total_len.is_none() {
                if let Some(ht) = hdr_total.filter(|&v| v > 0) {
                    total_len = Some(ht);
                }
            }

            if chunk.is_empty() {
                break;
            }
            out.extend_from_slice(&chunk);
            offset += chunk.len();

            if let Some(tot) = total_len {
                if tot > 0 && offset >= tot {
                    break;
                }
            }
            if chunk.len() < req_len {
                break;
            }
        }

        if out.is_empty() {
            return Err("فایل دریافتی خالی است".to_string());
        }

        let mime = detect_mime(&out);
        if out.len() <= 20 * 1024 * 1024 {
            if let Ok(cache_dir) = storage::media_cache_dir() {
                let _ = std::fs::write(cache_dir.join(&cache_key), &out);
            }
        }
        Ok((out, mime))
    }

    pub async fn fetch_media_payload(
        &self,
        file_id: &str,
        access_hash_rec: &str,
        dc_id: Option<i32>,
        known_size: Option<i64>,
        mime_hint: &str,
    ) -> Result<MediaPayload, String> {
        let (bytes, detected_mime) = self
            .download_rubika_file_bytes(
                file_id,
                access_hash_rec,
                dc_id,
                known_size.unwrap_or(0),
                32 * 1024 * 1024,
            )
            .await?;

        let final_mime = resolve_playable_mime(&detected_mime, mime_hint);

        let data_url = format!("data:{final_mime};base64,{}", B64.encode(&bytes));
        Ok(MediaPayload {
            data_url,
            mime_type: final_mime,
            byte_len: bytes.len(),
        })
    }

    pub async fn save_media_to_downloads(
        &self,
        file_id: &str,
        access_hash_rec: &str,
        dc_id: Option<i32>,
        known_size: Option<i64>,
        file_name: &str,
    ) -> Result<String, String> {
        let (bytes, _) = self
            .download_rubika_file_bytes(
                file_id,
                access_hash_rec,
                dc_id,
                known_size.unwrap_or(0),
                128 * 1024 * 1024,
            )
            .await?;
        let dl_dir = dirs::download_dir()
            .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join("Downloads"));
        std::fs::create_dir_all(&dl_dir).map_err(|e| e.to_string())?;
        let safe_name: String = file_name
            .chars()
            .map(|c| if c == '/' || c == '\\' || c == '\0' { '_' } else { c })
            .collect();
        let target_name = if safe_name.is_empty() {
            format!("rubika_{file_id}.bin")
        } else {
            safe_name
        };
        let path = dl_dir.join(target_name);
        std::fs::write(&path, &bytes).map_err(|e| format!("خطا در ذخیره فایل: {e}"))?;
        Ok(path.to_string_lossy().to_string())
    }

    pub async fn upload_and_send_file(
        &self,
        object_guid: &str,
        file_name: &str,
        mime_type: &str,
        base64_data: &str,
        caption: &str,
    ) -> Result<ChatMessage, String> {
        let bytes = B64
            .decode(base64_data.trim())
            .map_err(|e| format!("داده فایل نامعتبر است: {e}"))?;
        let mode = self.session.lock().await.mode.clone();
        let ext = file_name
            .rsplit('.')
            .next()
            .map(|s| s.to_ascii_lowercase())
            .filter(|s| !s.is_empty() && s.len() <= 8)
            .unwrap_or_else(|| "bin".to_string());

        let rubika_kind = if mime_type.starts_with("image/gif") {
            "Gif"
        } else if mime_type.starts_with("image/") {
            "Image"
        } else if mime_type.starts_with("video/") {
            "Video"
        } else if mime_type.starts_with("audio/") {
            "Music"
        } else {
            "File"
        };
        let ui_kind = match rubika_kind {
            "Image" => "photo",
            "Video" => "video",
            "Gif" => "gif",
            "Music" => "audio",
            _ => "document",
        };

        let mut fid = format!("up-{}", chrono::Utc::now().timestamp_millis());
        let mut access_hash_rec = String::new();
        let mut dc_id_num: i32 = 1;

        if mode == "user" {
            let req = self
                .call_api(
                    "requestSendFile",
                    json!({
                        "file_name": file_name,
                        "size": bytes.len(),
                        "mime": ext
                    }),
                    None,
                )
                .await?;

            let upload_id = val_as_id(&req["data"]["id"])
                .ok_or_else(|| "شناسه آپلود از روبیکا دریافت نشد".to_string())?;
            let access_hash_send = req["data"]["access_hash_send"]
                .as_str()
                .ok_or_else(|| "کد دسترسی آپلود دریافت نشد".to_string())?;
            let upload_url = req["data"]["upload_url"]
                .as_str()
                .ok_or_else(|| "آدرس سرور آپلود دریافت نشد".to_string())?;
            let upload_url_checked = self.firewall.check_url(upload_url)?;
            dc_id_num = val_as_i64(&req["data"]["dc_id"]).unwrap_or(1) as i32;

            let auth = self
                .session
                .lock()
                .await
                .auth
                .clone()
                .ok_or_else(|| "نشست کاربری یافت نشد".to_string())?;

            let part_size = 131_072usize;
            let total_parts = ((bytes.len().max(1) + part_size - 1) / part_size).max(1);
            for (idx, chunk) in bytes.chunks(part_size).enumerate() {
                let part_num = idx + 1;
                let resp = self
                    .http
                    .post(upload_url_checked.as_str())
                    .header("access-hash-send", access_hash_send)
                    .header("auth", &auth)
                    .header("file-id", &upload_id)
                    .header("part-number", part_num.to_string())
                    .header("total-part", total_parts.to_string())
                    .header("chunk-size", chunk.len().to_string())
                    .header("Content-Length", chunk.len().to_string())
                    .header("Origin", "https://web.rubika.ir")
                    .header("Referer", "https://web.rubika.ir/")
                    .body(chunk.to_vec())
                    .send()
                    .await
                    .map_err(|e| format!("خطا در ارسال بخش {part_num} فایل: {e}"))?;

                let up_status = resp.status();
                if !up_status.is_success() {
                    let err_bytes = resp.bytes().await.unwrap_or_default();
                    return Err(sanitize_http_error_body(up_status, &err_bytes));
                }

                let up_val: Value = resp
                    .json()
                    .await
                    .map_err(|e| format!("پاسخ نامعتبر آپلود: {e}"))?;
                if let Some(st) = up_val.get("status").and_then(|v| v.as_str()) {
                    if st != "OK" {
                        let det = up_val
                            .get("status_det")
                            .and_then(|v| v.as_str())
                            .unwrap_or("UPLOAD_ERROR");
                        return Err(format_rubika_status_det(st, det));
                    }
                }
                if part_num == total_parts {
                    access_hash_rec = up_val["data"]["access_hash_rec"]
                        .as_str()
                        .unwrap_or("")
                        .to_string();
                }
            }

            if access_hash_rec.is_empty() {
                return Err("تایید نهایی آپلود فایل از روبیکا دریافت نشد".to_string());
            }

            let rnd: u64 = rand::random::<u32>() as u64 + 100_000;
            let mut payload = json!({
                "object_guid": object_guid,
                "rnd": rnd,
                "file_inline": {
                    "file_id": upload_id,
                    "mime": ext,
                    "dc_id": dc_id_num,
                    "access_hash_rec": access_hash_rec,
                    "file_name": file_name,
                    "type": rubika_kind,
                    "size": bytes.len()
                }
            });
            if !caption.trim().is_empty() {
                payload["text"] = json!(caption.trim());
            }
            self.call_api("sendMessage", payload, None).await?;
            fid = upload_id;
        }

        let thumb_data_url = if ui_kind == "photo" || ui_kind == "gif" {
            Some(format!("data:{mime_type};base64,{base64_data}"))
        } else {
            None
        };

        let msg = ChatMessage {
            id: format!("rf-{}", chrono::Utc::now().timestamp_millis()),
            sender: "شما".to_string(),
            text: caption.trim().to_string(),
            time: chrono::Local::now().format("%H:%M").to_string(),
            outgoing: true,
            status: "delivered".to_string(),
            reply_to: None,
            reactions: vec![],
            is_voice: false,
            voice_duration: None,
            media: Some(MediaAttachment {
                kind: ui_kind.to_string(),
                file_id: fid,
                access_hash: access_hash_rec,
                storage_version: Some(dc_id_num),
                file_size: bytes.len() as i64,
                file_name: file_name.to_string(),
                mime_type: mime_type.to_string(),
                thumb_data_url,
                width: None,
                height: None,
                duration_secs: None,
            }),
        };

        let mut dialogs = self.dialogs.lock().await;
        if let Some(chat) = dialogs.iter_mut().find(|d| d.id == object_guid) {
            chat.messages.push(msg.clone());
            chat.last_message = if caption.trim().is_empty() {
                format!("📎 {file_name}")
            } else {
                caption.trim().to_string()
            };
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

    pub async fn start_or_get_group_voice_chat(
        &self,
        chat_guid: &str,
    ) -> Result<RubikaVoiceChatSession, String> {
        let mode = self.session.lock().await.mode.clone();
        if mode != "user" {
            return Err("ویس‌چت زنده در روبیکا نیازمند ورود با شماره موبایل است".to_string());
        }
        let res = self
            .call_api(
                "createGroupVoiceChat",
                json!({ "chat_guid": chat_guid }),
                None,
            )
            .await?;
        let data = &res["data"];
        let vc = if !data["group_voice_chat_update"]["group_voice_chat"].is_null() {
            &data["group_voice_chat_update"]["group_voice_chat"]
        } else if !data["exist_group_voice_chat"].is_null() {
            &data["exist_group_voice_chat"]
        } else {
            &data["group_voice_chat"]
        };
        let voice_chat_id = val_as_id(&vc["voice_chat_id"])
            .ok_or_else(|| "شناسه ویس‌چت از سرور روبیکا دریافت نشد".to_string())?;
        let title = vc["title"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .or_else(|| None)
            .unwrap_or_else(|| "گفتگوی صوتی زنده".to_string());
        let participants_count = val_as_i64(&vc["participants_count"]).unwrap_or(1);
        let self_guid = self.session.lock().await.user_guid.clone().unwrap_or_default();

        Ok(RubikaVoiceChatSession {
            voice_chat_id,
            chat_guid: chat_guid.to_string(),
            title,
            participants_count,
            self_guid,
            is_existing: !data["exist_group_voice_chat"].is_null(),
        })
    }

    pub async fn join_group_voice_chat(
        &self,
        chat_guid: &str,
        voice_chat_id: &str,
        sdp_offer_data: &str,
    ) -> Result<RubikaVoiceChatJoinResult, String> {
        let self_guid = self.session.lock().await.user_guid.clone().unwrap_or_default();
        let res = self
            .call_api(
                "joinGroupVoiceChat",
                json!({
                    "chat_guid": chat_guid,
                    "voice_chat_id": voice_chat_id,
                    "sdp_offer_data": sdp_offer_data,
                    "self_object_guid": self_guid
                }),
                None,
            )
            .await?;
        let data = &res["data"];
        let sdp_answer_data = data["sdp_answer_data"]
            .as_str()
            .unwrap_or("")
            .to_string();
        if sdp_answer_data.is_empty() {
            return Err("پاسخ SDP برای اتصال صوتی از روبیکا دریافت نشد".to_string());
        }
        let participants_count = val_as_i64(
            &data["group_voice_chat_update"]["group_voice_chat"]["participants_count"],
        )
        .unwrap_or(1);
        Ok(RubikaVoiceChatJoinResult {
            voice_chat_id: voice_chat_id.to_string(),
            sdp_answer_data,
            participants_count,
        })
    }

    pub async fn set_group_voice_chat_state(
        &self,
        chat_guid: &str,
        voice_chat_id: &str,
        action: &str,
    ) -> Result<(), String> {
        let self_guid = self.session.lock().await.user_guid.clone().unwrap_or_default();
        let _ = self
            .call_api(
                "setGroupVoiceChatState",
                json!({
                    "chat_guid": chat_guid,
                    "voice_chat_id": voice_chat_id,
                    "action": action,
                    "participant_object_guid": self_guid
                }),
                None,
            )
            .await?;
        Ok(())
    }

    pub async fn leave_group_voice_chat(
        &self,
        chat_guid: &str,
        voice_chat_id: &str,
        discard: bool,
    ) -> Result<(), String> {
        let method = if discard {
            "discardGroupVoiceChat"
        } else {
            "leaveGroupVoiceChat"
        };
        let _ = self
            .call_api(
                method,
                json!({
                    "chat_guid": chat_guid,
                    "voice_chat_id": voice_chat_id
                }),
                None,
            )
            .await?;
        Ok(())
    }

    pub async fn get_live_stream_info(
        &self,
        live_id: &str,
        access_token: &str,
    ) -> Result<Value, String> {
        self.call_api(
            "getLivePlayUrl",
            json!({
                "live_id": live_id,
                "access_token": access_token
            }),
            None,
        )
        .await
    }

    pub async fn get_call_logs(&self) -> Vec<RubikaCallLogSummary> {
        let dialogs = self.dialogs.lock().await;
        let mut logs = Vec::new();
        for d in dialogs.iter() {
            for m in &d.messages {
                if m.text.contains("تماس ") || m.text.contains("پخش زنده") {
                    logs.push(RubikaCallLogSummary {
                        id: m.id.clone(),
                        chat_id: d.id.clone(),
                        title: d.title.clone(),
                        summary: m.text.clone(),
                        time: m.time.clone(),
                        missed: m.text.contains("ناموفق") || m.text.contains("بی‌پاسخ"),
                    });
                }
            }
        }
        logs.reverse();
        logs
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RubikaVoiceChatSession {
    pub voice_chat_id: String,
    pub chat_guid: String,
    pub title: String,
    pub participants_count: i64,
    pub self_guid: String,
    pub is_existing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RubikaVoiceChatJoinResult {
    pub voice_chat_id: String,
    pub sdp_answer_data: String,
    pub participants_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RubikaCallLogSummary {
    pub id: String,
    pub chat_id: String,
    pub title: String,
    pub summary: String,
    pub time: String,
    pub missed: bool,
}

fn val_as_id(v: &Value) -> Option<String> {
    v.as_str()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .or_else(|| v.as_i64().map(|n| n.to_string()))
        .or_else(|| v.as_u64().map(|n| n.to_string()))
}

fn val_as_i64(v: &Value) -> Option<i64> {
    v.as_i64()
        .or_else(|| v.as_u64().and_then(|n| i64::try_from(n).ok()))
        .or_else(|| v.as_str().and_then(|s| s.trim().parse::<i64>().ok()))
}

fn val_as_i32(v: &Value) -> Option<i32> {
    val_as_i64(v).and_then(|n| i32::try_from(n).ok())
}

fn format_rubika_time(v: &Value) -> Option<String> {
    let ts = val_as_i64(v)?;
    if ts <= 0 {
        return None;
    }
    let secs = if ts > 1_000_000_000_000 { ts / 1000 } else { ts };
    chrono::DateTime::from_timestamp(secs, 0)
        .map(|dt| dt.with_timezone(&chrono::Local).format("%H:%M").to_string())
}

fn format_duration_mmss(secs: Option<i32>) -> Option<String> {
    let s = secs.filter(|&n| n > 0)?;
    Some(format!("{}:{:02}", s / 60, s % 60))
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

pub fn extract_rubika_avatar(ch: &Value) -> (Option<String>, Option<String>, Option<i32>) {
    let av = [&ch["abs_object"]["avatar_thumbnail"], &ch["avatar_thumbnail"]]
        .into_iter()
        .find(|v| !v.is_null());
    let Some(av) = av else {
        return (None, None, None);
    };
    let fid = val_as_id(&av["file_id"]);
    let hash = av["access_hash_rec"]
        .as_str()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let dc_id = val_as_i32(&av["dc_id"]);
    match (fid, hash) {
        (Some(f), Some(h)) => (Some(f), Some(h), Some(dc_id.unwrap_or(1))),
        _ => (None, None, None),
    }
}

fn normalize_thumb_data_url(v: &Value) -> Option<String> {
    let raw = v.as_str()?.trim();
    if raw.is_empty() {
        return None;
    }
    if raw.starts_with("data:") {
        Some(raw.to_string())
    } else {
        Some(format!("data:image/jpeg;base64,{raw}"))
    }
}

fn normalize_rubika_mime(raw: &str, kind: &str) -> String {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.contains('/') {
        return trimmed;
    }
    match trimmed.as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "mp4" | "m4v" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "mkv" => "video/x-matroska",
        "ogg" | "oga" | "opus" => "audio/ogg",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "m4a" | "aac" => "audio/mp4",
        "pdf" => "application/pdf",
        _ => match kind {
            "photo" => "image/jpeg",
            "sticker" => "image/webp",
            "gif" => "image/gif",
            "video" => "video/mp4",
            "voice" => "audio/ogg",
            "audio" => "audio/mpeg",
            _ => "application/octet-stream",
        },
    }
    .to_string()
}

fn default_ext_for_kind(kind: &str, mime_raw: &str) -> &'static str {
    let m = mime_raw.trim().to_ascii_lowercase();
    if !m.is_empty() && !m.contains('/') && m.len() <= 6 {
        return match m.as_str() {
            "jpg" | "jpeg" => "jpg",
            "png" => "png",
            "webp" => "webp",
            "gif" => "gif",
            "mp4" => "mp4",
            "webm" => "webm",
            "mov" => "mov",
            "mp3" => "mp3",
            "ogg" | "opus" => "ogg",
            "wav" => "wav",
            "pdf" => "pdf",
            _ => match kind {
                "photo" => "jpg",
                "sticker" => "webp",
                "gif" => "gif",
                "video" => "mp4",
                "voice" => "ogg",
                "audio" => "mp3",
                _ => "bin",
            },
        };
    }
    match kind {
        "photo" => "jpg",
        "sticker" => "webp",
        "gif" => "gif",
        "video" => "mp4",
        "voice" => "ogg",
        "audio" => "mp3",
        _ => "bin",
    }
}

pub fn extract_rubika_media(m: &Value) -> Option<MediaAttachment> {
    if let Some(fi) = m.get("file_inline").filter(|v| !v.is_null() && v.is_object()) {
        let fid = val_as_id(&fi["file_id"])?;
        let access_hash = fi["access_hash_rec"]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("")
            .to_string();
        let dc_id = val_as_i32(&fi["dc_id"]).unwrap_or(1);
        let raw_type = fi["type"].as_str().unwrap_or("").trim().to_ascii_lowercase();
        let raw_mime = fi["mime"].as_str().unwrap_or("").trim();
        let raw_name = fi["file_name"].as_str().unwrap_or("").trim();
        let raw_mime_l = raw_mime.to_ascii_lowercase();
        let raw_name_l = raw_name.to_ascii_lowercase();

        let kind = match raw_type.as_str() {
            "image" | "photo" => "photo",
            "video" | "round" => "video",
            "gif" => "gif",
            "voice" => "voice",
            "music" | "audio" => "audio",
            _ => {
                if raw_mime_l == "gif" || raw_name_l.ends_with(".gif") {
                    "gif"
                } else if matches!(raw_mime_l.as_str(), "jpg" | "jpeg" | "png" | "webp" | "image/jpeg" | "image/png" | "image/webp")
                    || raw_name_l.ends_with(".jpg")
                    || raw_name_l.ends_with(".jpeg")
                    || raw_name_l.ends_with(".png")
                    || raw_name_l.ends_with(".webp")
                {
                    "photo"
                } else if matches!(raw_mime_l.as_str(), "mp4" | "webm" | "mov" | "video/mp4" | "video/webm")
                    || raw_name_l.ends_with(".mp4")
                    || raw_name_l.ends_with(".webm")
                    || raw_name_l.ends_with(".mov")
                {
                    "video"
                } else if matches!(raw_mime_l.as_str(), "ogg" | "opus" | "wav" | "audio/ogg") {
                    "voice"
                } else if matches!(raw_mime_l.as_str(), "mp3" | "m4a" | "aac" | "audio/mpeg") {
                    "audio"
                } else {
                    "document"
                }
            }
        }
        .to_string();

        let mime_type = normalize_rubika_mime(raw_mime, &kind);
        let file_name = if !raw_name.is_empty() {
            raw_name.to_string()
        } else {
            let ext = default_ext_for_kind(&kind, raw_mime);
            format!("{kind}_{fid}.{ext}")
        };
        let file_size = val_as_i64(&fi["size"]).unwrap_or(0);
        let width = val_as_i32(&fi["width"]);
        let height = val_as_i32(&fi["height"]);
        let duration_secs = val_as_i32(&fi["time"]);
        let thumb_data_url = normalize_thumb_data_url(&fi["thumb_inline"]);

        return Some(MediaAttachment {
            kind,
            file_id: fid,
            access_hash,
            storage_version: Some(dc_id),
            file_size,
            file_name,
            mime_type,
            thumb_data_url,
            width,
            height,
            duration_secs,
        });
    }

    if let Some(st) = m.get("sticker").filter(|v| !v.is_null() && v.is_object()) {
        let sf = st.get("file").filter(|v| !v.is_null()).unwrap_or(st);
        let fid = val_as_id(&sf["file_id"])?;
        let access_hash = sf["access_hash_rec"]
            .as_str()
            .map(str::trim)
            .unwrap_or("")
            .to_string();
        let dc_id = val_as_i32(&sf["dc_id"]).unwrap_or(1);
        let raw_mime = sf["mime"].as_str().unwrap_or("webp").trim();
        let file_size = val_as_i64(&sf["size"]).unwrap_or(0);
        let emoji = st["emoji_character"].as_str().unwrap_or("").trim();
        let file_name = if emoji.is_empty() {
            format!("sticker_{fid}.webp")
        } else {
            format!("استیکر {emoji}.webp")
        };
        return Some(MediaAttachment {
            kind: "sticker".to_string(),
            file_id: fid,
            access_hash,
            storage_version: Some(dc_id),
            file_size,
            file_name,
            mime_type: normalize_rubika_mime(raw_mime, "sticker"),
            thumb_data_url: None,
            width: None,
            height: None,
            duration_secs: None,
        });
    }

    None
}

fn format_rubika_event_text(ev: &Value, pnames: &HashMap<String, String>) -> String {
    let performer = ev["performer_object"]["object_guid"]
        .as_str()
        .and_then(|g| pnames.get(g))
        .cloned();
    let title = ev["title"].as_str().map(str::trim).unwrap_or("");
    let ev_type = ev["type"].as_str().unwrap_or("");
    match ev_type {
        "GroupCreated" => {
            if title.is_empty() {
                "ℹ️ گروه ایجاد شد".to_string()
            } else {
                format!("ℹ️ گروه «{title}» ایجاد شد")
            }
        }
        "ChannelCreated" => {
            if title.is_empty() {
                "ℹ️ کانال ایجاد شد".to_string()
            } else {
                format!("ℹ️ کانال «{title}» ایجاد شد")
            }
        }
        "TitleUpdate" => {
            if title.is_empty() {
                "✏️ نام گفتگو تغییر کرد".to_string()
            } else {
                format!("✏️ نام گفتگو به «{title}» تغییر یافت")
            }
        }
        "PhotoUpdate" => "🖼️ تصویر نمایه گفتگو به‌روزرسانی شد".to_string(),
        "RemovePhoto" => "🖼️ تصویر نمایه گفتگو حذف شد".to_string(),
        "JoinedGroupByLink" => performer
            .map(|p| format!("👤 {p} با لینک دعوت عضو شد"))
            .unwrap_or_else(|| "👤 کاربر با لینک دعوت عضو شد".to_string()),
        "AddedGroupMembers" => {
            let count = ev["peer_objects"].as_array().map(|a| a.len()).unwrap_or(0);
            if count > 0 {
                format!("👥 {count} عضو جدید اضافه شد")
            } else {
                "👥 عضو جدید به گفتگو اضافه شد".to_string()
            }
        }
        "LeaveGroup" => performer
            .map(|p| format!("👋 {p} گفتگو را ترک کرد"))
            .unwrap_or_else(|| "👋 یکی از اعضا گفتگو را ترک کرد".to_string()),
        "RemoveGroupMembers" => "🚫 یکی از اعضا از گفتگو حذف شد".to_string(),
        "PinnedMessageUpdated" => "📌 پیام سنجاق‌شده تغییر یافت".to_string(),
        _ => "ℹ️ رویداد گفتگو".to_string(),
    }
}

fn format_rubika_fallback_text(m: &Value, pnames: &HashMap<String, String>) -> String {
    if let Some(st) = m.get("sticker").filter(|v| !v.is_null()) {
        let emoji = st["emoji_character"].as_str().unwrap_or("").trim();
        return if emoji.is_empty() {
            "🎨 استیکر".to_string()
        } else {
            format!("🎨 استیکر {emoji}")
        };
    }
    if let Some(poll) = m.get("poll").filter(|v| !v.is_null()) {
        let q = poll["question"].as_str().unwrap_or("").trim();
        let mut lines = vec![if q.is_empty() {
            "📊 نظرسنجی".to_string()
        } else {
            format!("📊 نظرسنجی: {q}")
        }];
        if let Some(opts) = poll["options"].as_array() {
            for opt in opts.iter().take(8) {
                let ot = opt["text"].as_str().or_else(|| opt.as_str()).unwrap_or("").trim();
                let votes = val_as_i64(&opt["voter_count"]).unwrap_or(0);
                if !ot.is_empty() {
                    if votes > 0 {
                        lines.push(format!("• {ot} ({votes} رأی)"));
                    } else {
                        lines.push(format!("• {ot}"));
                    }
                }
            }
        }
        return lines.join("\n");
    }
    if let Some(loc) = m.get("location").filter(|v| !v.is_null()) {
        let lat = loc["latitude"].as_f64();
        let lon = loc["longitude"].as_f64();
        return match (lat, lon) {
            (Some(la), Some(lo)) => format!("📍 موقعیت مکانی ({la:.5}, {lo:.5})"),
            _ => "📍 موقعیت مکانی".to_string(),
        };
    }
    if let Some(cm) = m.get("contact_message").filter(|v| !v.is_null()) {
        let first = cm["first_name"].as_str().unwrap_or("").trim();
        let last = cm["last_name"].as_str().unwrap_or("").trim();
        let name = format!("{first} {last}").trim().to_string();
        let phone = cm["phone_number"].as_str().unwrap_or("").trim();
        return match (name.is_empty(), phone.is_empty()) {
            (false, false) => format!("👤 مخاطب: {name} ({phone})"),
            (false, true) => format!("👤 مخاطب: {name}"),
            (true, false) => format!("👤 مخاطب: {phone}"),
            (true, true) => "👤 مخاطب".to_string(),
        };
    }
    if let Some(rp) = m.get("rubino_post_data").filter(|v| !v.is_null()) {
        let cap = rp["caption"].as_str().unwrap_or("").trim();
        return if cap.is_empty() {
            "🎬 پست روبینو".to_string()
        } else {
            format!("🎬 پست روبینو: {cap}")
        };
    }
    if let Some(mc) = m.get("message_call").filter(|v| !v.is_null()) {
        let reason = mc["discard_reason"].as_str().unwrap_or("");
        let dur = val_as_i32(&mc["duration"]).unwrap_or(0);
        let is_video = mc["call_type"].as_str().map(|s| s.contains("Video")).unwrap_or(false)
            || mc["is_video"].as_bool().unwrap_or(false);
        let icon = if is_video { "📹" } else { "📞" };
        let label = if is_video { "تماس تصویری" } else { "تماس صوتی" };
        return match reason {
            "Missed" => format!("{icon} {label} بی‌پاسخ"),
            "Canceled" => format!("{icon} {label} لغوشده"),
            "Busy" => format!("{icon} {label} (مشغول)"),
            _ if dur > 0 => format!(
                "{icon} {label} ({})",
                format_duration_mmss(Some(dur)).unwrap_or_else(|| format!("{dur} ثانیه"))
            ),
            _ => format!("{icon} {label}"),
        };
    }
    if let Some(lv) = m.get("live_data").filter(|v| !v.is_null()) {
        let title = lv["title"].as_str().unwrap_or("").trim();
        return if title.is_empty() {
            "🔴 پخش زنده".to_string()
        } else {
            format!("🔴 پخش زنده: {title}")
        };
    }
    if let Some(ev) = m.get("event_data").filter(|v| !v.is_null()) {
        return format_rubika_event_text(ev, pnames);
    }
    "💬 پیام".to_string()
}

pub fn extract_rubika_last_preview(m: &Value) -> String {
    let txt = m["text"].as_str().map(str::trim).unwrap_or("");
    if let Some(media) = extract_rubika_media(m) {
        let tag = match media.kind.as_str() {
            "photo" => "📷 تصویر",
            "video" => "🎬 ویدیو",
            "voice" => "🎤 پیام صوتی",
            "audio" => "🎵 فایل صوتی",
            "gif" => "🎞️ گیف",
            "sticker" => "🎨 استیکر",
            _ => "📎 فایل",
        };
        return if txt.is_empty() {
            if media.kind == "document" && !media.file_name.is_empty() {
                format!("📎 {}", media.file_name)
            } else {
                tag.to_string()
            }
        } else {
            format!("{tag}: {txt}")
        };
    }
    if !txt.is_empty() {
        return txt.to_string();
    }
    format_rubika_fallback_text(m, &HashMap::new())
}

pub fn parse_rubika_message(
    m: &Value,
    pnames: &HashMap<String, String>,
    my_guid: &str,
    idx: usize,
) -> (i64, ChatMessage) {
    let id_str = val_as_id(&m["message_id"]).unwrap_or_else(|| format!("msg-{idx}"));
    let sort_key = val_as_i64(&m["time"])
        .or_else(|| id_str.parse::<i64>().ok())
        .unwrap_or(idx as i64);
    let author = m["author_object_guid"].as_str().unwrap_or("").to_string();
    let outgoing =
        (!my_guid.is_empty() && author == my_guid) || m["is_mine"].as_bool().unwrap_or(false);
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
    let media = extract_rubika_media(m);
    let is_voice = media.as_ref().map(|x| x.kind == "voice").unwrap_or(false);
    let voice_duration = if is_voice {
        format_duration_mmss(media.as_ref().and_then(|x| x.duration_secs))
    } else {
        None
    };

    let raw_caption = m["text"].as_str().map(str::trim).unwrap_or("").to_string();
    let mut body = if !raw_caption.is_empty() {
        raw_caption
    } else if media.is_some() {
        // Rendered natively via MediaBubble; avoid showing a bare placeholder string like "ویدیو".
        String::new()
    } else {
        format_rubika_fallback_text(m, pnames)
    };

    if let Some(fwd) = m.get("forwarded_from").filter(|v| !v.is_null()) {
        let fwd_guid = fwd["object_guid"].as_str().unwrap_or("");
        let fwd_name = pnames
            .get(fwd_guid)
            .cloned()
            .unwrap_or_else(|| "کانال / کاربر".to_string());
        body = if body.is_empty() {
            format!("↪ هدایت‌شده از {fwd_name}")
        } else {
            format!("↪ هدایت‌شده از {fwd_name}:\n{body}")
        };
    }

    let reply_to = val_as_id(&m["reply_to_message_id"]).map(|rid| format!("پاسخ به #{rid}"));

    (
        sort_key,
        ChatMessage {
            id: id_str,
            sender,
            text: body,
            time,
            outgoing,
            status: "read".to_string(),
            reply_to,
            reactions: vec![],
            is_voice,
            voice_duration,
            media,
        },
    )
}

fn resolve_playable_mime(detected: &str, hint: &str) -> String {
    let hint_l = hint.trim().to_ascii_lowercase();
    if detected != "application/octet-stream" {
        if detected == "video/mp4" && hint_l.starts_with("audio/") {
            return "audio/mp4".to_string();
        }
        if detected == "video/webm" && (hint_l.starts_with("audio/") || hint_l.contains("opus") || hint_l.contains("voice")) {
            return "audio/webm".to_string();
        }
        return detected.to_string();
    }
    match hint_l.as_str() {
        "audio/opus" | "opus" | "voice" | "application/ogg" => "audio/ogg".to_string(),
        "" => "application/octet-stream".to_string(),
        _ => hint.trim().to_string(),
    }
}

fn detect_mime(bytes: &[u8]) -> String {
    if bytes.starts_with(b"\xFF\xD8\xFF") {
        "image/jpeg".to_string()
    } else if bytes.starts_with(b"\x89PNG\r\n\x1A\n") {
        "image/png".to_string()
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "image/webp".to_string()
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WAVE" {
        "audio/wav".to_string()
    } else if bytes.starts_with(b"GIF8") {
        "image/gif".to_string()
    } else if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
        "video/mp4".to_string()
    } else if bytes.starts_with(b"\x1A\x45\xDF\xA3") {
        "video/webm".to_string()
    } else if bytes.starts_with(b"OggS") {
        "audio/ogg".to_string()
    } else if bytes.starts_with(b"fLaC") {
        "audio/flac".to_string()
    } else if bytes.starts_with(b"ID3") || (bytes.len() >= 2 && bytes[0] == 0xFF && (bytes[1] & 0xE0) == 0xE0) {
        "audio/mpeg".to_string()
    } else if bytes.starts_with(b"%PDF") {
        "application/pdf".to_string()
    } else {
        "application/octet-stream".to_string()
    }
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
            avatar_file_id: None,
            avatar_access_hash: None,
            avatar_storage_version: None,
            handle: None,
            is_official: false,
            is_bot: false,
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
                is_voice: false,
                voice_duration: None,
                media: None,
            }],
        },
        ChatDialog {
            id: "ch-rubika".to_string(),
            title: "کانال رسمی روبیکا".to_string(),
            category: "channel".to_string(),
            avatar_initials: "رب".to_string(),
            avatar_color: "#00BFA5".to_string(),
            avatar_file_id: None,
            avatar_access_hash: None,
            avatar_storage_version: None,
            handle: Some("rubika".to_string()),
            is_official: true,
            is_bot: false,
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
                is_voice: false,
                voice_duration: None,
                media: None,
            }],
        },
        ChatDialog {
            id: "grp-design".to_string(),
            title: "طراحی رابط و موشن".to_string(),
            category: "group".to_string(),
            avatar_initials: "طم".to_string(),
            avatar_color: "#5E35B1".to_string(),
            avatar_file_id: None,
            avatar_access_hash: None,
            avatar_storage_version: None,
            handle: None,
            is_official: false,
            is_bot: false,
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
                is_voice: false,
                voice_duration: None,
                media: None,
            }],
        },
        ChatDialog {
            id: "dm-amir".to_string(),
            title: "امیرحسین رضایی".to_string(),
            category: "private".to_string(),
            avatar_initials: "ار".to_string(),
            avatar_color: "#00897B".to_string(),
            avatar_file_id: None,
            avatar_access_hash: None,
            avatar_storage_version: None,
            handle: Some("amir_dev".to_string()),
            is_official: false,
            is_bot: false,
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
                is_voice: false,
                voice_duration: None,
                media: None,
            }],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_avatar_and_video_image_sticker_messages() {
        let ch = json!({
            "object_guid": "u0ABC",
            "abs_object": {
                "avatar_thumbnail": {
                    "file_id": 99123456,
                    "dc_id": 14,
                    "access_hash_rec": "HASH_AV"
                }
            }
        });
        let (fid, hash, dc) = extract_rubika_avatar(&ch);
        assert_eq!(fid.as_deref(), Some("99123456"));
        assert_eq!(hash.as_deref(), Some("HASH_AV"));
        assert_eq!(dc, Some(14));

        let pnames = HashMap::new();
        let vid_msg = json!({
            "message_id": 1001,
            "time": 1700000000,
            "author_object_guid": "u0ABC",
            "file_inline": {
                "file_id": 555666,
                "dc_id": 7,
                "access_hash_rec": "VID_HASH",
                "type": "Video",
                "mime": "mp4",
                "file_name": "clip.mp4",
                "size": 204800,
                "thumb_inline": "AAAA",
                "time": 19
            }
        });
        let (_, parsed_vid) = parse_rubika_message(&vid_msg, &pnames, "u0ME", 0);
        assert_eq!(parsed_vid.text, "");
        let med = parsed_vid.media.expect("video attachment");
        assert_eq!(med.kind, "video");
        assert_eq!(med.file_id, "555666");
        assert_eq!(med.storage_version, Some(7));
        assert_eq!(med.mime_type, "video/mp4");
        assert_eq!(
            med.thumb_data_url.as_deref(),
            Some("data:image/jpeg;base64,AAAA")
        );

        let sticker_msg = json!({
            "message_id": 1002,
            "time": 1700000010,
            "author_object_guid": "u0ME",
            "sticker": {
                "emoji_character": "🔥",
                "file": {
                    "file_id": "777888",
                    "dc_id": "3",
                    "access_hash_rec": "ST_HASH",
                    "mime": "webp",
                    "size": 32100
                }
            }
        });
        let (_, parsed_st) = parse_rubika_message(&sticker_msg, &pnames, "u0ME", 1);
        assert!(parsed_st.outgoing);
        let st_med = parsed_st.media.expect("sticker attachment");
        assert_eq!(st_med.kind, "sticker");
        assert_eq!(st_med.storage_version, Some(3));
        assert_eq!(st_med.mime_type, "image/webp");
    }

    #[test]
    fn formats_status_det_and_sanitizes_http_errors() {
        assert!(format_rubika_status_det("ERROR_GENERIC", "INVALID_AUTH").contains("منقضی"));
        assert!(format_rubika_status_det("ERROR_ACTION", "NOT_REGISTERED").contains("NOT_REGISTERED"));
        assert!(format_rubika_status_det("ERROR_GENERIC", "TOO_REQUESTS").contains("TOO_REQUESTS"));

        let html_411 = b"<!DOCTYPE HTML PUBLIC \"-//W3C//DTD HTML 4.01//EN\"><html><body><h2>HTTP Error 411. The request must be chunked or have a content length.</h2></body></html>";
        let clean = sanitize_http_error_body(reqwest::StatusCode::LENGTH_REQUIRED, html_411);
        assert!(clean.contains("HTTP 411"));
        assert!(!clean.contains('<'));
        assert!(!clean.contains('>'));

        let json_err = br#"{"status":"ERROR_GENERIC","status_det":"INVALID_AUTH"}"#;
        let clean_json = sanitize_http_error_body(reqwest::StatusCode::UNAUTHORIZED, json_err);
        assert!(clean_json.contains("HTTP 401"));
        assert!(clean_json.contains("INVALID_AUTH"));
    }

    #[test]
    fn parses_rubika_call_and_live_messages() {
        let pnames = HashMap::new();
        let call_msg = json!({
            "message_id": 2001,
            "time": 1700000100,
            "author_object_guid": "u0PEER",
            "message_call": {
                "discard_reason": "Hangup",
                "duration": 75,
                "call_type": "Voice"
            }
        });
        let (_, parsed_call) = parse_rubika_message(&call_msg, &pnames, "u0ME", 0);
        assert!(parsed_call.text.contains("تماس صوتی"));
        assert!(parsed_call.text.contains("1:15"));

        let missed_msg = json!({
            "message_id": 2002,
            "time": 1700000200,
            "author_object_guid": "u0PEER",
            "message_call": {
                "discard_reason": "Missed",
                "is_video": true
            }
        });
        let (_, parsed_missed) = parse_rubika_message(&missed_msg, &pnames, "u0ME", 1);
        assert!(parsed_missed.text.contains("تماس تصویری بی‌پاسخ"));
    }
}
