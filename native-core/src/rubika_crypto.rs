//! MessengerGo v6 cryptographic primitives for Rubika (`web.rubika.ir`).

use aes::cipher::{block_padding::Pkcs7, BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use base64::{
    engine::general_purpose::{
        STANDARD as B64, STANDARD_NO_PAD, URL_SAFE, URL_SAFE_NO_PAD,
    },
    Engine as _,
};
use pkcs8::{DecodePrivateKey, EncodePrivateKey, EncodePublicKey, LineEnding};
use rand::Rng;
use rsa::pkcs1v15::SigningKey;
use rsa::sha2::Sha256;
use rsa::signature::{RandomizedSigner, SignatureEncoding};
use rsa::{Oaep, RsaPrivateKey, RsaPublicKey};
use sha1::Sha1;

type Aes256CbcEnc = cbc::Encryptor<aes::Aes256>;
type Aes256CbcDec = cbc::Decryptor<aes::Aes256>;

const ZERO_IV: [u8; 16] = [0u8; 16];

/// Derives the 32-byte AES passphrase from a 32-char Rubika `auth` or `tmp_session` token.
pub fn create_secret_passphrase(auth: &str) -> String {
    if auth.len() < 32 {
        return format!("{auth:0<32}");
    }
    let t = &auth[0..8];
    let i = &auth[8..16];
    let combined = format!("{}{}{}{}", &auth[16..24], t, &auth[24..32], i);
    combined
        .chars()
        .map(|c| {
            if c.is_ascii_digit() {
                let d = (c as u8) - b'0';
                (b'0' + ((5 + d) % 10)) as char
            } else if c.is_ascii_lowercase() {
                let d = (c as u8) - b'a';
                (b'a' + ((9 + d) % 26)) as char
            } else {
                c
            }
        })
        .collect()
}

/// Transforms `auth` or base64 public key using Rubika v6 `em()` substitution cipher.
pub fn change_auth_type(input: &str) -> String {
    input
        .chars()
        .map(|c| {
            if c.is_ascii_digit() {
                let d = (c as u8) - b'0';
                (b'0' + ((13 - d) % 10)) as char
            } else if c.is_ascii_uppercase() {
                let d = (c as u8) - b'A';
                (b'A' + ((29 - d) % 26)) as char
            } else if c.is_ascii_lowercase() {
                let d = (c as u8) - b'a';
                (b'a' + ((32 - d) % 26)) as char
            } else {
                c
            }
        })
        .collect()
}

pub fn random_tmp_session() -> String {
    let mut rng = rand::thread_rng();
    (0..32)
        .map(|_| (b'a' + rng.gen_range(0..26)) as char)
        .collect()
}

pub fn encrypt_payload(json_str: &str, auth_key: &str) -> Result<String, String> {
    let secret = create_secret_passphrase(auth_key);
    let key_bytes = secret.as_bytes();
    if key_bytes.len() != 32 {
        return Err("Secret passphrase must be 32 bytes".to_string());
    }
    let cipher = Aes256CbcEnc::new_from_slices(key_bytes, &ZERO_IV)
        .map_err(|e| format!("AES init error: {e}"))?;
    let pt = json_str.as_bytes();
    let mut buf = vec![0u8; pt.len() + 16];
    buf[..pt.len()].copy_from_slice(pt);
    let ct = cipher
        .encrypt_padded_mut::<Pkcs7>(&mut buf, pt.len())
        .map_err(|e| format!("AES pad error: {e}"))?;
    Ok(B64.encode(ct))
}

pub fn decrypt_payload(data_enc: &str, auth_key: &str) -> Result<String, String> {
    let secret = create_secret_passphrase(auth_key);
    let key_bytes = secret.as_bytes();
    let trimmed = data_enc.trim();
    let mut ct = B64
        .decode(trimmed)
        .or_else(|_| URL_SAFE.decode(trimmed))
        .or_else(|_| STANDARD_NO_PAD.decode(trimmed))
        .or_else(|_| URL_SAFE_NO_PAD.decode(trimmed))
        .map_err(|e| format!("Base64 decode error: {e}"))?;
    let cipher = Aes256CbcDec::new_from_slices(key_bytes, &ZERO_IV)
        .map_err(|e| format!("AES init error: {e}"))?;
    let pt = cipher
        .decrypt_padded_mut::<Pkcs7>(&mut ct)
        .map_err(|e| format!("AES decrypt error: {e}"))?;
    String::from_utf8(pt.to_vec()).map_err(|e| format!("UTF-8 decode error: {e}"))
}

pub struct RsaKeyPair {
    pub public_key_b64_transformed: String,
    pub private_key_pem: String,
}

pub fn generate_rsa_pair() -> Result<RsaKeyPair, String> {
    let mut rng = rand::thread_rng();
    let priv_key = RsaPrivateKey::new(&mut rng, 1024).map_err(|e| format!("RSA keygen: {e}"))?;
    let pub_key = RsaPublicKey::from(&priv_key);
    let pub_pem_raw = pub_key
        .to_public_key_pem(LineEnding::LF)
        .map_err(|e| e.to_string())?;
    let pub_pem = pub_pem_raw.trim_end();
    let priv_pem = priv_key
        .to_pkcs8_pem(LineEnding::LF)
        .map_err(|e| e.to_string())?
        .to_string();
    let pub_b64 = B64.encode(pub_pem.as_bytes());
    let transformed = change_auth_type(&pub_b64);
    Ok(RsaKeyPair {
        public_key_b64_transformed: transformed,
        private_key_pem: priv_pem,
    })
}

pub fn decrypt_oaep_auth(encrypted_auth_b64: &str, private_key_pem: &str) -> Result<String, String> {
    let priv_key =
        RsaPrivateKey::from_pkcs8_pem(private_key_pem).map_err(|e| format!("PEM parse: {e}"))?;
    let ct = B64
        .decode(encrypted_auth_b64.trim())
        .map_err(|e| format!("Auth base64 error: {e}"))?;
    let padding = Oaep::new::<Sha1>();
    let pt = priv_key
        .decrypt(padding, &ct)
        .map_err(|e| format!("RSA-OAEP decrypt error: {e}"))?;
    String::from_utf8(pt).map_err(|e| e.to_string())
}

pub fn sign_data_enc(data_enc: &str, private_key_pem: &str) -> Result<String, String> {
    let priv_key =
        RsaPrivateKey::from_pkcs8_pem(private_key_pem).map_err(|e| format!("PEM parse: {e}"))?;
    let signing_key = SigningKey::<Sha256>::new(priv_key);
    let mut rng = rand::thread_rng();
    let sig = signing_key.sign_with_rng(&mut rng, data_enc.as_bytes());
    Ok(B64.encode(sig.to_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aes_roundtrip_matches_session_key_with_digits() {
        let auth = "0123456789abcdefghijklmnopqrstuv";
        let secret = create_secret_passphrase(auth);
        assert_eq!(secret.len(), 32);
        // Digits in positions 16..24 stay letters; positions 0..8 shift +5 mod 10 at indices 8..16
        assert_eq!(&secret[8..16], "56789012");
        let sample = r#"{"method":"getChats","input":{"start_id":null}}"#;
        let enc = encrypt_payload(sample, auth).unwrap();
        let dec = decrypt_payload(&enc, auth).unwrap();
        assert_eq!(dec, sample);
    }

    #[test]
    fn aes_roundtrip_matches_session_key() {
        let tmp = "abcdefghijklmnopqrstuvwxyzabcdef";
        let sample = r#"{"method":"sendCode","input":{"phone_number":"989123456789"}}"#;
        let enc = encrypt_payload(sample, tmp).unwrap();
        let dec = decrypt_payload(&enc, tmp).unwrap();
        assert_eq!(dec, sample);
    }

    #[test]
    fn change_auth_type_transforms_digits_and_letters() {
        let out = change_auth_type("09Az");
        assert_eq!(out.len(), 4);
        assert_ne!(out, "09Az");
    }

    #[test]
    fn rsa_sign_succeeds() {
        let kp = generate_rsa_pair().unwrap();
        let sig = sign_data_enc("test_payload", &kp.private_key_pem).unwrap();
        assert!(!sig.is_empty());

        let priv_key = RsaPrivateKey::from_pkcs8_pem(&kp.private_key_pem).unwrap();
        let pub_key = RsaPublicKey::from(&priv_key);
        let verifying_key = rsa::pkcs1v15::VerifyingKey::<Sha256>::new(pub_key);
        let sig_bytes = B64.decode(&sig).unwrap();
        let signature = rsa::pkcs1v15::Signature::try_from(sig_bytes.as_slice()).unwrap();
        use rsa::signature::Verifier;
        verifying_key.verify(b"test_payload", &signature).unwrap();
    }

    #[test]
    fn public_key_pem_has_no_trailing_newline() {
        let kp = generate_rsa_pair().unwrap();
        // change_auth_type is an involution on ASCII digits/letters.
        let b64 = change_auth_type(&kp.public_key_b64_transformed);
        let pem_bytes = B64.decode(b64).unwrap();
        let pem = String::from_utf8(pem_bytes).unwrap();
        assert!(pem.starts_with("-----BEGIN PUBLIC KEY-----"));
        assert!(pem.ends_with("-----END PUBLIC KEY-----"));
        assert!(!pem.ends_with('\n'));
    }

    #[test]
    fn urlsafe_base64_ciphertext_decrypts() {
        let auth = "abcdefghijklmnopqrstuvwxyzabcdef";
        let sample = r#"{"status":"OK","test":"url_safe_padding_check_123456"}"#;
        let enc_std = encrypt_payload(sample, auth).unwrap();
        let raw = B64.decode(&enc_std).unwrap();
        let enc_urlsafe = URL_SAFE.encode(raw);
        let dec = decrypt_payload(&enc_urlsafe, auth).unwrap();
        assert_eq!(dec, sample);
    }
}
