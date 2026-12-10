use crate::privacy::PrivacyFirewall;
use crate::rubika_crypto::{
    change_auth_type, decrypt_oaep_auth, decrypt_payload, encrypt_payload, generate_rsa_pair,
    random_tmp_session, sign_data_enc,
};
use crate::storage::{self, StoredSession};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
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
        }
    }

    fn client_meta() -> Value {
        json!({
            "app_name": "Main",
            "app_version": "3.2.1",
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

        let _ = self.fetch_chats().await;

        Ok(AuthStepResponse {
            status: "authenticated".to_string(),
            phone_code_hash: None,
            tmp_session: None,
            display_name: Some(first_name),
            message: "ورود امن به روبیکا انجام شد.".to_string(),
        })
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

        let res = self.call_api("getChats", json!({}), None).await?;
        let chats = res["data"]["chats"]
            .as_array()
            .cloned()
            .unwrap_or_default();

        let mut mapped = Vec::new();
        for ch in chats.iter().take(40) {
            let guid = ch["object_guid"].as_str().unwrap_or("").to_string();
            if guid.is_empty() {
                continue;
            }
            let title = ch["abs_object"]["title"]
                .as_str()
                .or_else(|| ch["abs_object"]["first_name"].as_str())
                .unwrap_or("گفتگو")
                .to_string();
            let obj_type = ch["abs_object"]["type"].as_str().unwrap_or("User");
            let category = match obj_type {
                "Group" => "group",
                "Channel" => "channel",
                "Bot" => "bot",
                _ => "private",
            }
            .to_string();
            let last_msg = ch["last_message"]["text"]
                .as_str()
                .unwrap_or("[پیام رسانه‌ای]")
                .to_string();
            let unread = ch["count_unread"].as_u64().unwrap_or(0) as u32;

            mapped.push(ChatDialog {
                id: guid,
                title: title.clone(),
                category,
                avatar_initials: title.chars().take(2).collect(),
                avatar_color: "#1E88E5".to_string(),
                last_message: last_msg,
                last_time: "اکنون".to_string(),
                unread,
                pinned: false,
                verified: ch["abs_object"]["is_verified"].as_bool().unwrap_or(false),
                online: false,
                subtitle: "روبیکا".to_string(),
                messages: vec![],
            });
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

        let res = self
            .call_api(
                "getMessages",
                json!({
                    "object_guid": object_guid,
                    "sort": "FromMax",
                    "limit": 40
                }),
                None,
            )
            .await?;

        let my_guid = self.session.lock().await.user_guid.clone().unwrap_or_default();
        let msgs_arr = res["data"]["messages"]
            .as_array()
            .cloned()
            .unwrap_or_default();

        let mut list: Vec<ChatMessage> = msgs_arr
            .iter()
            .rev()
            .map(|m| {
                let id = m["message_id"].as_str().unwrap_or("").to_string();
                let author = m["author_object_guid"].as_str().unwrap_or("").to_string();
                let outgoing = !my_guid.is_empty() && author == my_guid;
                ChatMessage {
                    id,
                    sender: if outgoing {
                        "شما".to_string()
                    } else {
                        "کاربر".to_string()
                    },
                    text: m["text"].as_str().unwrap_or("[رسانه / فایل]").to_string(),
                    time: "اکنون".to_string(),
                    outgoing,
                    status: "read".to_string(),
                    reply_to: None,
                    reactions: vec![],
                }
            })
            .collect();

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
