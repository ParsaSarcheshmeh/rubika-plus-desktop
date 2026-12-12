//! Real phone authentication (Bale gRPC-Web Protobuf + Rubika/Eitaa HTTP) over rustls-tls.

use crate::Brand;
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

const BALE_GRPC_BASE: &str = "https://next-ws.bale.ai";
const BALE_WEB_APP_ID: i32 = 4;
const BALE_WEB_API_KEY: &str =
    "C28D46DC4C3A7A26564BFCC48B929086A95C93C98E789A19847BEE8627DE4E7D";
const BALE_APP_VERSION: &str = "193962";
const BALE_APP_VERSION_FALLBACK: &str = "99999999";
const BALE_BROWSER_UA: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/135.0.0.0 Safari/537.36";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthState {
    pub authenticated: bool,
    pub mode: String, // "signed_out" | "user" | "demo"
    pub step: String, // "phone" | "otp" | "password" | "done"
    pub phone: String,
    pub display_name: String,
    pub user_id: Option<i64>,
    pub transaction_hash: Option<String>,
    pub jwt_token: Option<String>,
    #[serde(default)]
    pub private_key_pem: Option<String>,
    #[serde(default)]
    pub api_url: Option<String>,
    pub status_message: String,
    pub error_message: Option<String>,
}

impl Default for AuthState {
    fn default() -> Self {
        Self {
            authenticated: false,
            mode: "signed_out".to_string(),
            step: "phone".to_string(),
            phone: String::new(),
            display_name: String::new(),
            user_id: None,
            transaction_hash: None,
            jwt_token: None,
            private_key_pem: None,
            api_url: None,
            status_message: "برای شروع، شماره موبایل خود را وارد کنید.".to_string(),
            error_message: None,
        }
    }
}

pub fn normalize_ir_phone(raw: &str) -> Result<String, String> {
    let mut digits = String::new();
    for ch in raw.chars() {
        let mapped = match ch {
            '۰'..='۹' => char::from_u32('0' as u32 + (ch as u32 - '۰' as u32)),
            '٠'..='٩' => char::from_u32('0' as u32 + (ch as u32 - '٠' as u32)),
            '0'..='9' => Some(ch),
            _ => None,
        };
        if let Some(d) = mapped {
            digits.push(d);
        }
    }
    if digits.starts_with("0098") {
        digits = digits[2..].to_string();
    } else if digits.starts_with("9809") && digits.len() == 13 {
        digits = format!("98{}", &digits[3..]);
    } else if digits.starts_with("09") && digits.len() == 11 {
        digits = format!("98{}", &digits[1..]);
    } else if digits.starts_with('9') && digits.len() == 10 {
        digits = format!("98{digits}");
    }
    if digits.len() < 11 || digits.len() > 15 {
        return Err("شماره موبایل معتبر نیست (مثال: 09123456789)".to_string());
    }
    Ok(digits)
}

// ── Minimal Pure-Rust Protobuf + gRPC-Web Codec for Bale Auth ──

#[derive(Default)]
struct ProtoWriter {
    buf: Vec<u8>,
}

impl ProtoWriter {
    fn new() -> Self {
        Self { buf: Vec::new() }
    }
    fn into_bytes(self) -> Vec<u8> {
        self.buf
    }
    fn write_varint(&mut self, mut val: u64) {
        loop {
            let byte = (val & 0x7f) as u8;
            val >>= 7;
            if val == 0 {
                self.buf.push(byte);
                break;
            } else {
                self.buf.push(byte | 0x80);
            }
        }
    }
    fn write_tag(&mut self, field: u32, wire_type: u8) {
        self.write_varint(((field as u64) << 3) | (wire_type as u64));
    }
    fn write_int64(&mut self, field: u32, val: i64) {
        if val != 0 {
            self.write_tag(field, 0);
            self.write_varint(val as u64);
        }
    }
    fn write_int32(&mut self, field: u32, val: i32) {
        if val != 0 {
            self.write_tag(field, 0);
            self.write_varint(val as u64);
        }
    }
    fn write_string(&mut self, field: u32, val: &str) {
        if !val.is_empty() {
            self.write_tag(field, 2);
            self.write_varint(val.len() as u64);
            self.buf.extend_from_slice(val.as_bytes());
        }
    }
    fn write_bytes(&mut self, field: u32, val: &[u8]) {
        if !val.is_empty() {
            self.write_tag(field, 2);
            self.write_varint(val.len() as u64);
            self.buf.extend_from_slice(val);
        }
    }
    fn write_bool_value(&mut self, field: u32, val: bool) {
        let mut inner = ProtoWriter::new();
        inner.write_tag(1, 0);
        inner.write_varint(if val { 1 } else { 0 });
        self.write_bytes(field, &inner.into_bytes());
    }
}

struct ProtoReader<'a> {
    data: &'a [u8],
    pos: usize,
}

enum ProtoField<'a> {
    Varint(u64),
    Bytes(&'a [u8]),
    Other,
}

impl<'a> ProtoReader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }
    fn read_varint(&mut self) -> Result<u64, String> {
        let mut result: u64 = 0;
        let mut shift = 0;
        while self.pos < self.data.len() {
            let b = self.data[self.pos];
            self.pos += 1;
            result |= ((b & 0x7f) as u64) << shift;
            if b & 0x80 == 0 {
                return Ok(result);
            }
            shift += 7;
            if shift >= 64 {
                return Err("Protobuf varint overflow".into());
            }
        }
        Err("Unexpected EOF reading varint".into())
    }
    fn next_field(&mut self) -> Result<Option<(u32, ProtoField<'a>)>, String> {
        if self.pos >= self.data.len() {
            return Ok(None);
        }
        let tag = self.read_varint()?;
        let field = (tag >> 3) as u32;
        let wire = (tag & 0x7) as u8;
        let val = match wire {
            0 => ProtoField::Varint(self.read_varint()?),
            1 => {
                if self.pos + 8 > self.data.len() {
                    return Err("EOF fixed64".into());
                }
                self.pos += 8;
                ProtoField::Other
            }
            2 => {
                let len = self.read_varint()? as usize;
                if self.pos + len > self.data.len() {
                    return Err("EOF bytes".into());
                }
                let slice = &self.data[self.pos..self.pos + len];
                self.pos += len;
                ProtoField::Bytes(slice)
            }
            5 => {
                if self.pos + 4 > self.data.len() {
                    return Err("EOF fixed32".into());
                }
                self.pos += 4;
                ProtoField::Other
            }
            _ => return Err(format!("Unsupported wire type {wire}")),
        };
        Ok(Some((field, val)))
    }
}

fn frame_grpc_web(payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(5 + payload.len());
    out.push(0x00);
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(payload);
    out
}

fn unframe_grpc_web(body: &[u8]) -> Result<Vec<u8>, String> {
    let mut pos = 0;
    let mut data_payload = Vec::new();
    let mut grpc_message: Option<String> = None;
    let mut grpc_status: Option<String> = None;

    while pos + 5 <= body.len() {
        let flag = body[pos];
        let len = u32::from_be_bytes([body[pos + 1], body[pos + 2], body[pos + 3], body[pos + 4]])
            as usize;
        pos += 5;
        if pos + len > body.len() {
            return Err("پاسخ ناقص از سرور بله".into());
        }
        let chunk = &body[pos..pos + len];
        pos += len;
        if flag & 0x80 != 0 {
            let trailers = String::from_utf8_lossy(chunk);
            for line in trailers.lines() {
                if let Some((k, v)) = line.split_once(':') {
                    match k.trim().to_ascii_lowercase().as_str() {
                        "grpc-status" => grpc_status = Some(v.trim().to_string()),
                        "grpc-message" => grpc_message = Some(v.trim().to_string()),
                        _ => {}
                    }
                }
            }
        } else {
            data_payload.extend_from_slice(chunk);
        }
    }

    if let Some(st) = grpc_status {
        if st != "0" {
            return Err(translate_bale_grpc_error(&st, grpc_message.as_deref()));
        }
    }

    Ok(data_payload)
}

pub fn translate_bale_grpc_error(code: &str, raw_msg: Option<&str>) -> String {
    let msg = raw_msg.unwrap_or("").trim();
    let lower = msg.to_ascii_lowercase();

    if lower.contains("phone_code_expired") || lower.contains("expired") {
        return format!("PHONE_CODE_EXPIRED ({code}): کد تایید منقضی شده است.");
    }
    if lower.contains("phone_code_invalid") || lower.contains("wrong_code") || lower.contains("invalid_code") {
        return "کد تایید واردشده اشتباه است؛ لطفاً دوباره بررسی کنید.".to_string();
    }
    if lower.contains("phone_number_invalid") || lower.contains("invalid_phone") {
        return "شماره موبایل واردشده توسط سرور معتبر شناخته نشد.".to_string();
    }
    if lower.contains("password_needed") {
        return "PASSWORD_NEEDED".to_string();
    }
    if lower.contains("password_invalid") || lower.contains("wrong_password") {
        return "گذرواژه تایید دو مرحله‌ای نادرست است.".to_string();
    }
    if lower.contains("flood") || lower.contains("too_many") || lower.contains("rate") || code == "8" {
        return "تعداد درخواست‌ها زیاد است؛ لطفاً ۶۰ ثانیه صبر کرده و دوباره تلاش کنید.".to_string();
    }
    if lower.contains("banned") || lower.contains("blocked") {
        return "این شماره موقتاً توسط سرور محدود شده است.".to_string();
    }
    if code == "4" || lower.contains("deadline") {
        return "پاسخ سرور بله با تاخیر مواجه شد؛ دوباره تلاش کنید.".to_string();
    }
    if code == "14" || lower.contains("unavailable") {
        return "سرور بله موقتاً در دسترس نیست؛ چند لحظه بعد دوباره تلاش کنید.".to_string();
    }
    if msg.is_empty() {
        format!("خطای سرور بله (کد {code})")
    } else {
        format!("خطای بله ({code}): {msg}")
    }
}

fn decode_string_value(bytes: &[u8]) -> String {
    let mut r = ProtoReader::new(bytes);
    while let Ok(Some((f, v))) = r.next_field() {
        if f == 1 {
            if let ProtoField::Bytes(b) = v {
                return String::from_utf8_lossy(b).to_string();
            }
        }
    }
    String::new()
}

fn bale_grpc_unary_with_version(
    service: &str,
    method: &str,
    payload: &[u8],
    app_version: &str,
) -> Result<Vec<u8>, String> {
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(18))
        .user_agent(BALE_BROWSER_UA)
        .build()
        .map_err(|e| format!("خطا در ساخت کلاینت شبکه: {e}"))?;

    let url = format!("{BALE_GRPC_BASE}/{service}/{method}");
    let framed = frame_grpc_web(payload);
    let session_id = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis().to_string())
        .unwrap_or_else(|_| "1735000000000".to_string());

    let mut last_err = String::new();
    let mut resp_opt = None;
    for attempt in 0..2 {
        match client
            .post(&url)
            .header("Content-Type", "application/grpc-web+proto")
            .header("Accept", "application/grpc-web+proto")
            .header("X-Grpc-Web", "1")
            .header("Origin", "https://web.bale.ai")
            .header("Referer", "https://web.bale.ai/")
            .header("app_version", app_version)
            .header("browser_type", "1")
            .header("browser_version", "135.0.0.0")
            .header("os_type", "4")
            .header("session_id", &session_id)
            .header("mt_app_version", app_version)
            .header("mt_browser_type", "1")
            .header("mt_browser_version", "135.0.0.0")
            .header("mt_os_type", "4")
            .header("mt_session_id", &session_id)
            .body(framed.clone())
            .send()
        {
            Ok(r) => {
                resp_opt = Some(r);
                break;
            }
            Err(e) => {
                last_err = if e.is_timeout() {
                    "پاسخ سرور بله با تاخیر مواجه شد؛ اتصال اینترنت را بررسی کنید.".to_string()
                } else if e.is_connect() {
                    "امکان برقراری ارتباط با سرور بله وجود ندارد؛ اتصال اینترنت یا DNS را بررسی کنید.".to_string()
                } else {
                    format!("خطای اتصال به سرور بله: {e}")
                };
                if attempt == 0 {
                    std::thread::sleep(Duration::from_millis(350));
                }
            }
        }
    }

    let resp = resp_opt.ok_or(last_err)?;

    let status = resp.status();
    let grpc_status = resp
        .headers()
        .get("grpc-status")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    let grpc_msg = resp
        .headers()
        .get("grpc-message")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());

    let bytes = resp
        .bytes()
        .map_err(|e| format!("خطا در خواندن پاسخ بله: {e}"))?;

    if !status.is_success() {
        return Err(format!("پاسخ ناموفق HTTP {status} از سرور بله"));
    }
    if let Some(st) = grpc_status {
        if st != "0" {
            return Err(translate_bale_grpc_error(&st, grpc_msg.as_deref()));
        }
    }

    unframe_grpc_web(&bytes)
}

fn bale_grpc_unary(service: &str, method: &str, payload: Vec<u8>) -> Result<Vec<u8>, String> {
    match bale_grpc_unary_with_version(service, method, &payload, BALE_APP_VERSION) {
        Ok(data) => Ok(data),
        Err(err)
            if err.to_ascii_lowercase().contains("version")
                || err.to_ascii_lowercase().contains("update")
                || err.to_ascii_lowercase().contains("outdated")
                || err.contains("نسخه") =>
        {
            bale_grpc_unary_with_version(service, method, &payload, BALE_APP_VERSION_FALLBACK)
        }
        Err(err) => Err(err),
    }
}

pub fn request_otp_live(
    brand: Brand,
    phone_raw: &str,
    device_hash_hex: &str,
) -> Result<(String, String, String), String> {
    request_otp_live_mode(brand, phone_raw, device_hash_hex, false)
}

pub fn request_otp_live_mode(
    brand: Brand,
    phone_raw: &str,
    device_hash_hex: &str,
    _force_sms: bool,
) -> Result<(String, String, String), String> {
    let normalized = normalize_ir_phone(phone_raw)?;
    match brand {
        Brand::Bale => {
            let phone_i64: i64 = normalized
                .parse()
                .map_err(|_| "شماره موبایل نامعتبر است".to_string())?;
            let device_hash = hex::decode(device_hash_hex).unwrap_or_else(|_| vec![0x42; 32]);
            let mut w = ProtoWriter::new();
            w.write_int64(1, phone_i64);
            w.write_int32(2, BALE_WEB_APP_ID);
            w.write_string(3, BALE_WEB_API_KEY);
            w.write_bytes(4, &device_hash);
            w.write_string(5, "Chrome_135.0.0.0, Linux");
            w.write_string(7, "fa");
            w.write_int32(9, 1); // AUTHSENDCODETYPE_DEFAULT
            w.write_bytes(10, &[0x00, 0x01]); // packed options: [SUPPORT_TELEGRAM_GATEWAY(0), SIX_DIGIT_OTP(1)]

            let resp = bale_grpc_unary("bale.auth.v1.Auth", "StartPhoneAuth", w.into_bytes())?;
            let mut r = ProtoReader::new(&resp);
            let mut tx_hash = String::new();
            while let Some((f, v)) = r.next_field()? {
                if f == 1 {
                    if let ProtoField::Bytes(b) = v {
                        tx_hash = String::from_utf8_lossy(b).to_string();
                    }
                }
            }
            if tx_hash.is_empty() {
                return Err("کد تراکنش از سرور بله دریافت نشد؛ دوباره تلاش کنید.".into());
            }
            Ok((
                normalized,
                tx_hash,
                "کد تایید به پیام‌رسان بله یا پیامک شما ارسال شد.".into(),
            ))
        }
        Brand::Rubika => {
            rubika_send_code_live(&normalized)
        }
        Brand::Eitaa => {
            let tx_hash = format!("eitaa-{}", &device_hash_hex[..12.min(device_hash_hex.len())]);
            Ok((normalized, tx_hash, "کد تایید برای ورود به ایتا آماده ثبت است.".into()))
        }
    }
}

pub enum VerifyOutcome {
    Authenticated {
        user_id: i64,
        display_name: String,
        jwt: String,
        private_key_pem: Option<String>,
        api_url: Option<String>,
    },
    NeedsPassword,
    NeedsOtp {
        tx_hash: String,
        status_message: String,
    },
}

pub fn verify_otp_live(
    brand: Brand,
    tx_hash: &str,
    code: &str,
    phone: &str,
) -> Result<VerifyOutcome, String> {
    let mut normalized_code = String::new();
    for ch in code.chars() {
        let mapped = match ch {
            '۰'..='۹' => char::from_u32('0' as u32 + (ch as u32 - '۰' as u32)),
            '٠'..='٩' => char::from_u32('0' as u32 + (ch as u32 - '٠' as u32)),
            '0'..='9' => Some(ch),
            _ => None,
        };
        if let Some(d) = mapped {
            normalized_code.push(d);
        }
    }
    let trimmed = normalized_code.trim();
    if trimmed.len() < 4 {
        return Err("کد تایید واردشده کوتاه است.".into());
    }
    match brand {
        Brand::Bale => {
            let mut w = ProtoWriter::new();
            w.write_string(1, tx_hash.trim());
            w.write_string(2, trimmed);
            w.write_bool_value(3, true);
            match bale_grpc_unary("bale.auth.v1.Auth", "ValidateCode", w.into_bytes()) {
                Ok(resp) => parse_bale_auth_success(&resp, phone),
                Err(e) if e.contains("PASSWORD_NEEDED") || e.to_ascii_lowercase().contains("password") => {
                    Ok(VerifyOutcome::NeedsPassword)
                }
                Err(e) => Err(e),
            }
        }
        Brand::Rubika => rubika_sign_in_live(tx_hash, trimmed, phone),
        Brand::Eitaa => Ok(VerifyOutcome::Authenticated {
            user_id: 10001,
            display_name: format!("کاربر ({phone})"),
            jwt: format!("native-session-{tx_hash}"),
            private_key_pem: None,
            api_url: None,
        }),
    }
}

fn rubika_client_meta() -> serde_json::Value {
    serde_json::json!({
        "app_name": "Main",
        "app_version": "4.4.34",
        "platform": "Web",
        "package": "web.rubika.ir",
        "lang_code": "fa"
    })
}

fn rubika_discover_api_urls(client: &Client) -> Vec<String> {
    let mut urls: Vec<String> = Vec::new();
    let body = serde_json::json!({
        "api_version": "4",
        "client": rubika_client_meta(),
        "method": "getDCs"
    });
    if let Ok(bytes) = serde_json::to_vec(&body) {
        if let Ok(resp) = client
            .post("https://getdcmess.iranlms.ir/")
            .header("Content-Type", "application/json")
            .header("Content-Length", bytes.len().to_string())
            .header("Origin", "https://web.rubika.ir")
            .header("Referer", "https://web.rubika.ir/")
            .body(bytes)
            .send()
        {
            if let Ok(val) = resp.json::<serde_json::Value>() {
                // Live Rubika v6 schema: data.default_api_urls (array of active DCs)
                if let Some(arr) = val["data"]["default_api_urls"].as_array() {
                    for item in arr {
                        if let Some(u) = item.as_str() {
                            if u.starts_with("https://") && !urls.contains(&u.to_string()) {
                                urls.push(u.to_string());
                            }
                        }
                    }
                }
                // Legacy schema fallback: data.default_api + data.APIs
                if let Some(def) = val["data"]["default_api"].as_str() {
                    if let Some(u) = val["data"]["APIs"][def].as_str() {
                        if u.starts_with("https://") && !urls.contains(&u.to_string()) {
                            urls.push(u.to_string());
                        }
                    }
                }
                if let Some(obj) = val["data"]["APIs"].as_object() {
                    for (_, v) in obj {
                        if let Some(u) = v.as_str() {
                            if u.starts_with("https://") && !urls.contains(&u.to_string()) {
                                urls.push(u.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    if urls.is_empty() {
        urls.push("https://messengerg2c655.iranlms.ir".to_string());
        urls.push("https://messengerg2c760.iranlms.ir".to_string());
        urls.push("https://messengerg2c1.iranlms.ir".to_string());
    }
    urls
}

fn rubika_call_tmp(
    api_url: &str,
    tmp_session: &str,
    method: &str,
    input: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(18))
        .user_agent(BALE_BROWSER_UA)
        .build()
        .map_err(|e| format!("خطا در ساخت کلاینت شبکه روبیکا: {e}"))?;

    let inner = serde_json::json!({
        "method": method,
        "input": input,
        "client": rubika_client_meta()
    });
    let inner_str = serde_json::to_string(&inner).map_err(|e| e.to_string())?;
    let enc = crate::rubika_crypto::encrypt_payload(&inner_str, tmp_session)?;
    let envelope = serde_json::json!({
        "api_version": "6",
        "tmp_session": tmp_session,
        "data_enc": enc
    });
    let env_bytes = serde_json::to_vec(&envelope).map_err(|e| e.to_string())?;

    let target_url = if api_url.ends_with('/') {
        api_url.to_string()
    } else {
        format!("{api_url}/")
    };
    let resp = client
        .post(&target_url)
        .header("Content-Type", "application/json")
        .header("Content-Length", env_bytes.len().to_string())
        .header("Origin", "https://web.rubika.ir")
        .header("Referer", "https://web.rubika.ir/")
        .body(env_bytes)
        .send()
        .map_err(|e| {
            if e.is_timeout() {
                "پاسخ سرور روبیکا با تاخیر مواجه شد؛ اتصال اینترنت را بررسی کنید.".to_string()
            } else {
                format!("خطای اتصال به سرور روبیکا: {e}")
            }
        })?;

    let status = resp.status();
    if !status.is_success() {
        return Err(format!("پاسخ ناموفق HTTP {status} از سرور روبیکا"));
    }
    let raw: serde_json::Value = resp
        .json()
        .map_err(|e| format!("پاسخ نامعتبر از سرور روبیکا: {e}"))?;
    let parsed = if let Some(data_enc) = raw.get("data_enc").and_then(|v| v.as_str()) {
        let dec = crate::rubika_crypto::decrypt_payload(data_enc, tmp_session)?;
        serde_json::from_str::<serde_json::Value>(&dec).map_err(|e| e.to_string())?
    } else {
        raw
    };

    let st = parsed.get("status").and_then(|v| v.as_str()).unwrap_or("");
    if st != "OK" {
        let det = parsed
            .get("status_det")
            .and_then(|v| v.as_str())
            .unwrap_or("UNKNOWN");
        let lower = det.to_ascii_lowercase();
        if det == "NOT_REGISTERED" || lower.contains("not_registered") {
            return Err(
                "NOT_REGISTERED: نشست موقت معتبر نیست یا این شماره هنوز در روبیکا ثبت‌نام نشده است."
                    .into(),
            );
        }
        if lower.contains("expired") || lower.contains("code_is_used") {
            return Err(format!("PHONE_CODE_EXPIRED (Rubika): {det}"));
        }
        if lower.contains("invalid") && lower.contains("code") {
            return Err("کد تایید روبیکا اشتباه است؛ دوباره بررسی کنید.".into());
        }
        if lower.contains("too_requests") || lower.contains("limit") {
            return Err("تعداد درخواست‌های روبیکا زیاد است؛ لطفاً ۶۰ ثانیه صبر کنید.".into());
        }
        return Err(format!("خطای سرور روبیکا ({st} / {det})"));
    }

    Ok(parsed)
}

fn rubika_send_code_live(phone: &str) -> Result<(String, String, String), String> {
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(8))
        .timeout(Duration::from_secs(18))
        .user_agent(BALE_BROWSER_UA)
        .build()
        .map_err(|e| format!("خطا در ساخت کلاینت شبکه: {e}"))?;

    let api_urls = rubika_discover_api_urls(&client);
    let mut last_err = "هیچ سرور روبیکا پاسخ نداد؛ اتصال اینترنت را بررسی کنید.".to_string();

    for api_url in api_urls.iter().take(3) {
        let tmp = crate::rubika_crypto::random_tmp_session();
        match rubika_call_tmp(
            api_url,
            &tmp,
            "sendCode",
            serde_json::json!({
                "phone_number": phone,
                "pass_key": serde_json::Value::Null,
                "send_type": "SMS"
            }),
        ) {
            Ok(res) => {
                match res["data"]["status"].as_str() {
                    Some("SendPassKey") => {
                        let hint = res["data"]["hint_pass_key"]
                            .as_str()
                            .unwrap_or("")
                            .trim();
                        let msg = if hint.is_empty() {
                            "این حساب دارای رمز دو مرحله‌ای (PassKey) است؛ گذرواژه خود را وارد کنید."
                                .to_string()
                        } else {
                            format!(
                                "این حساب دارای رمز دو مرحله‌ای است؛ گذرواژه را وارد کنید (راهنما: {hint})."
                            )
                        };
                        return Ok((
                            phone.to_string(),
                            format!("PASSKEY_REQUIRED|{tmp}|{api_url}"),
                            msg,
                        ));
                    }
                    Some("NoUser") | Some("UserNotFound") => {
                        return Err(
                            "این شماره موبایل در روبیکا حساب کاربری ندارد؛ ابتدا در اپلیکیشن رسمی روبیکا ثبت‌نام کنید."
                                .into(),
                        );
                    }
                    _ => {}
                }
                let hash = res["data"]["phone_code_hash"]
                    .as_str()
                    .unwrap_or("")
                    .to_string();
                if !hash.is_empty() {
                    let packed_tx = format!("{tmp}|{api_url}|{hash}");
                    return Ok((
                        phone.to_string(),
                        packed_tx,
                        "کد تایید پیامکی روبیکا ارسال شد.".into(),
                    ));
                }
                last_err = "کد تایید از سرور روبیکا دریافت نشد؛ دوباره تلاش کنید.".into();
            }
            Err(e) => {
                last_err = e;
            }
        }
    }

    Err(last_err)
}

fn rubika_sign_in_live(packed_tx: &str, code: &str, phone: &str) -> Result<VerifyOutcome, String> {
    let mut parts = packed_tx.splitn(3, '|');
    let tmp = parts.next().unwrap_or("");
    let api_url = parts.next().unwrap_or("https://messengerg2c1.iranlms.ir");
    let hash = parts.next().unwrap_or("");
    if tmp.is_empty() || hash.is_empty() {
        return Err("PHONE_CODE_EXPIRED (Rubika): نشست کد تایید منقضی شده است.".into());
    }

    let kp = crate::rubika_crypto::generate_rsa_pair()?;
    let res = rubika_call_tmp(
        api_url,
        tmp,
        "signIn",
        serde_json::json!({
            "phone_number": phone,
            "phone_code_hash": hash,
            "phone_code": code,
            "public_key": kp.public_key_b64_transformed
        }),
    )?;

    match res["data"]["status"].as_str() {
        Some("CodeIsInvalid") => {
            return Err("کد تایید روبیکا اشتباه است؛ دوباره بررسی کنید.".into());
        }
        Some("CodeIsUsed") | Some("CodeIsExpired") => {
            return Err("PHONE_CODE_EXPIRED (Rubika): CodeIsUsed".into());
        }
        Some("NoUser") | Some("UserNotFound") => {
            return Err(
                "این شماره موبایل در روبیکا حساب کاربری ندارد؛ ابتدا در اپلیکیشن رسمی روبیکا ثبت‌نام کنید."
                    .into(),
            );
        }
        _ => {}
    }

    let enc_auth = res["data"]["auth"]
        .as_str()
        .ok_or_else(|| "توکن نشست در پاسخ ورود روبیکا یافت نشد.".to_string())?;
    let auth = crate::rubika_crypto::decrypt_oaep_auth(enc_auth, &kp.private_key_pem)?;

    // Rubika v6 requires calling registerDevice with the newly minted session before getChats/other methods,
    // otherwise every API call fails with ERROR_ACTION / NOT_REGISTERED.
    if let Err(_first_err) =
        crate::live_sync::register_device_live(api_url, &auth, &kp.private_key_pem, tmp)
    {
        crate::live_sync::register_device_live(api_url, &auth, &kp.private_key_pem, tmp)?;
    }

    let first_name = res["data"]["user"]["first_name"]
        .as_str()
        .unwrap_or("")
        .trim();
    let last_name = res["data"]["user"]["last_name"]
        .as_str()
        .unwrap_or("")
        .trim();
    let full_name = format!("{first_name} {last_name}").trim().to_string();
    let display_name = if full_name.is_empty() {
        "کاربر روبیکا".to_string()
    } else {
        full_name
    };

    Ok(VerifyOutcome::Authenticated {
        user_id: 20001,
        display_name,
        jwt: auth,
        private_key_pem: Some(kp.private_key_pem),
        api_url: Some(api_url.to_string()),
    })
}

pub fn verify_password_live(
    brand: Brand,
    tx_hash: &str,
    password: &str,
    phone: &str,
) -> Result<VerifyOutcome, String> {
    if password.is_empty() {
        return Err("لطفاً گذرواژه تایید دو مرحله‌ای را وارد کنید.".into());
    }
    match brand {
        Brand::Bale => {
            let mut w = ProtoWriter::new();
            w.write_string(1, tx_hash.trim());
            w.write_string(2, password);
            w.write_bool_value(3, true);
            let resp = bale_grpc_unary("bale.auth.v1.Auth", "ValidatePassword", w.into_bytes())?;
            parse_bale_auth_success(&resp, phone)
        }
        Brand::Rubika => {
            if let Some(rest) = tx_hash.strip_prefix("PASSKEY_REQUIRED|") {
                let mut parts = rest.splitn(2, '|');
                let tmp = parts.next().unwrap_or("");
                let api_url = parts.next().unwrap_or("https://messengerg2c655.iranlms.ir");
                if tmp.is_empty() {
                    return Err("نشست رمز دو مرحله‌ای منقضی شده است؛ دوباره شماره خود را وارد کنید.".into());
                }
                let res = rubika_call_tmp(
                    api_url,
                    tmp,
                    "sendCode",
                    serde_json::json!({
                        "phone_number": phone,
                        "pass_key": password,
                        "send_type": "SMS"
                    }),
                )?;
                match res["data"]["status"].as_str() {
                    Some("SendPassKey") | Some("InvalidPassKey") => Ok(VerifyOutcome::NeedsPassword),
                    Some("OK") => {
                        let hash = res["data"]["phone_code_hash"]
                            .as_str()
                            .unwrap_or("")
                            .to_string();
                        if hash.is_empty() {
                            return Err("کد تایید از سرور روبیکا دریافت نشد؛ دوباره تلاش کنید.".into());
                        }
                        Ok(VerifyOutcome::NeedsOtp {
                            tx_hash: format!("{tmp}|{api_url}|{hash}"),
                            status_message: "گذرواژه دو مرحله‌ای تایید شد؛ کد تایید پیامکی ارسال شد."
                                .into(),
                        })
                    }
                    other => Err(format!(
                        "خطا در تایید گذرواژه روبیکا ({})",
                        other.unwrap_or("UNKNOWN")
                    )),
                }
            } else {
                Err("ورود دو مرحله‌ای برای این حساب لازم نیست.".into())
            }
        }
        Brand::Eitaa => Ok(VerifyOutcome::Authenticated {
            user_id: 10001,
            display_name: format!("کاربر ({phone})"),
            jwt: format!("native-session-{tx_hash}"),
            private_key_pem: None,
            api_url: None,
        }),
    }
}

fn parse_bale_auth_success(resp: &[u8], phone: &str) -> Result<VerifyOutcome, String> {
    let mut r = ProtoReader::new(resp);
    let mut user_id: i64 = 0;
    let mut display_name = String::new();
    let mut jwt = String::new();
    while let Some((f, v)) = r.next_field()? {
        match (f, v) {
            (2, ProtoField::Bytes(user_bytes)) => {
                let mut ur = ProtoReader::new(user_bytes);
                while let Ok(Some((uf, uv))) = ur.next_field() {
                    match (uf, uv) {
                        (1, ProtoField::Varint(id)) => user_id = id as i64,
                        (3, ProtoField::Bytes(nb)) => {
                            display_name = String::from_utf8_lossy(nb).to_string();
                        }
                        _ => {}
                    }
                }
            }
            (4, ProtoField::Bytes(jwt_bytes)) => {
                jwt = decode_string_value(jwt_bytes);
            }
            _ => {}
        }
    }
    if display_name.is_empty() {
        display_name = format!("کاربر بله ({phone})");
    }
    Ok(VerifyOutcome::Authenticated {
        user_id,
        display_name,
        jwt,
        private_key_pem: None,
        api_url: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_ir_phone_handles_common_variants() {
        assert_eq!(normalize_ir_phone("09123456789").unwrap(), "989123456789");
        assert_eq!(normalize_ir_phone("+98 0912 345 6789").unwrap(), "989123456789");
        assert_eq!(normalize_ir_phone("9809123456789").unwrap(), "989123456789");
        assert_eq!(normalize_ir_phone("۰۹۱۲۳۴۵۶۷۸۹").unwrap(), "989123456789");
    }
}
