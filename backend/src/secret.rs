//! パスワードの生成、照合、暗号化

use anyhow::{Context, anyhow, ensure};
use base64::{Engine, prelude::BASE64_STANDARD};
use chacha20poly1305::{
    Key, XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit, Payload},
};
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use rand::seq::IndexedRandom;
use sha2::{Digest, Sha256};
use uuid::Uuid;

/// 見間違えやすい 0 o 1 l i を除いた文字
const ALPHABET: &[u8] = b"23456789abcdefghjkmnpqrstuvwxyz";
const GROUPS: usize = 4;
const GROUP_LEN: usize = 4;
const NONCE_LEN: usize = 24;

/// 環境変数 `SECRET_KEY` から作る鍵。照合用と暗号化用を分ける。
#[derive(Clone)]
pub struct SecretKey {
    lookup: [u8; 32],
    encryption: [u8; 32],
}

impl SecretKey {
    /// 32バイト以上をBase64にした文字列から作る。
    pub fn from_base64(value: &str) -> anyhow::Result<Self> {
        let master = BASE64_STANDARD
            .decode(value.trim())
            .context("not valid Base64")?;
        ensure!(master.len() >= 32, "must be at least 32 bytes");
        let hkdf = Hkdf::<Sha256>::new(None, &master);
        let derive = |purpose: &[u8]| {
            let mut key = [0; 32];
            hkdf.expand(purpose, &mut key)
                .map_err(|error| anyhow!("failed to derive a key: {error}"))?;
            anyhow::Ok(key)
        };
        Ok(Self {
            lookup: derive(b"denpafest-admin password lookup")?,
            encryption: derive(b"denpafest-admin password encryption")?,
        })
    }

    /// ログイン時の照合に使う値。区切りや大文字小文字の違いは無視する。
    pub fn password_hmac(&self, password: &str) -> anyhow::Result<Vec<u8>> {
        let normalized: Vec<u8> = password
            .bytes()
            .filter(u8::is_ascii_alphanumeric)
            .map(|byte| byte.to_ascii_lowercase())
            .collect();
        let mut mac = <Hmac<Sha256> as hmac::KeyInit>::new_from_slice(&self.lookup)
            .context("failed to create an HMAC")?;
        mac.update(&normalized);
        Ok(mac.finalize().into_bytes().to_vec())
    }

    /// パスワードを暗号化する。別の団体の行へ写しても復号できないように、団体のIDと結び付ける。
    pub fn encrypt(&self, organization_id: Uuid, password: &str) -> anyhow::Result<Vec<u8>> {
        let nonce: [u8; NONCE_LEN] = rand::random();
        let ciphertext = self
            .cipher()
            .encrypt(
                &XNonce::from(nonce),
                Payload {
                    msg: password.as_bytes(),
                    aad: organization_id.as_bytes(),
                },
            )
            .map_err(|_| anyhow!("failed to encrypt a password"))?;
        Ok([nonce.as_slice(), &ciphertext].concat())
    }

    pub fn decrypt(&self, organization_id: Uuid, encrypted: &[u8]) -> anyhow::Result<String> {
        let (nonce, ciphertext) = encrypted
            .split_first_chunk::<NONCE_LEN>()
            .context("encrypted password is too short")?;
        let plaintext = self
            .cipher()
            .decrypt(
                &XNonce::from(*nonce),
                Payload {
                    msg: ciphertext,
                    aad: organization_id.as_bytes(),
                },
            )
            .map_err(|_| anyhow!("failed to decrypt a password; was SECRET_KEY changed?"))?;
        String::from_utf8(plaintext).context("decrypted password is not UTF-8")
    }

    fn cipher(&self) -> XChaCha20Poly1305 {
        XChaCha20Poly1305::new(&Key::from(self.encryption))
    }
}

/// `k7mp-3xqd-9rth-w2fn` の形のパスワードを作る。約79ビットの乱数にあたる。
pub fn generate_password() -> String {
    let mut rng = rand::rng();
    (0..GROUPS)
        .map(|_| {
            (0..GROUP_LEN)
                .filter_map(|_| ALPHABET.choose(&mut rng))
                .map(|&byte| char::from(byte))
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("-")
}

/// Cookieに入れる値と、DBに置くそのハッシュを作る。
pub fn generate_session_token() -> (String, Vec<u8>) {
    let token = base64::prelude::BASE64_URL_SAFE_NO_PAD.encode(rand::random::<[u8; 32]>());
    let hash = hash_session_token(&token);
    (token, hash)
}

pub fn hash_session_token(token: &str) -> Vec<u8> {
    Sha256::digest(token).to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(byte: u8) -> SecretKey {
        SecretKey::from_base64(&BASE64_STANDARD.encode([byte; 32])).unwrap()
    }

    #[test]
    fn generated_password_has_the_documented_shape() {
        let password = generate_password();
        let groups: Vec<_> = password.split('-').collect();
        assert_eq!(groups.len(), 4);
        for group in groups {
            assert_eq!(group.len(), 4);
            assert!(group.bytes().all(|byte| ALPHABET.contains(&byte)));
        }
        assert_ne!(password, generate_password());
    }

    #[test]
    fn lookup_ignores_separators_and_case() {
        let key = key(1);
        let expected = key.password_hmac("k7mp-3xqd-9rth-w2fn").unwrap();
        for input in ["K7MP3XQD9RTHW2FN", " k7mp 3xqd 9rth w2fn\n"] {
            assert_eq!(key.password_hmac(input).unwrap(), expected);
        }
        assert_ne!(key.password_hmac("k7mp-3xqd-9rth-w2fm").unwrap(), expected);
    }

    #[test]
    fn encrypted_password_is_bound_to_the_organization_and_key() {
        let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
        let encrypted = key(1).encrypt(a, "secret").unwrap();
        assert_eq!(key(1).decrypt(a, &encrypted).unwrap(), "secret");
        assert!(key(1).decrypt(b, &encrypted).is_err());
        assert!(key(2).decrypt(a, &encrypted).is_err());
    }

    #[test]
    fn short_keys_are_rejected() {
        assert!(SecretKey::from_base64(&BASE64_STANDARD.encode([1; 31])).is_err());
    }
}
