//! What the server must not read. `server/PROTOCOL.md` describes it.
use argon2::{Algorithm, Argon2, Params, Version};
use base64::{prelude::BASE64_URL_SAFE_NO_PAD as BASE64, Engine};
use chacha20poly1305::{
    aead::{Aead, Payload},
    KeyInit, XChaCha20Poly1305,
};
use serde::de::DeserializeOwned;
use serde_json::Value;
use sha2::{Digest, Sha256};

/// Read aloud and copied by hand, so it leaves out 0/O and 1/I/L.
pub const ALPHABET: &[u8; 31] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";
const NONCE: usize = 24;
/// Lengths are rounded up to this, so they say less about a title.
const BLOCK: usize = 64;

pub fn new_secret() -> String {
    let mut secret = String::new();
    while secret.len() < 8 {
        let [byte] = random();
        // 248 is the largest multiple of 31 that fits; above it, some letters would come up more often.
        if byte < 248 {
            secret.push(ALPHABET[usize::from(byte % 31)].into());
        }
    }
    secret
}
fn random<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).expect("Windows always has random numbers");
    bytes
}

/// The place of a text. A text from one place can't be passed off as another.
#[derive(Clone, Copy)]
pub enum Kind {
    Card,
    Info,
    Body,
}
impl Kind {
    fn name(self) -> &'static [u8] {
        match self {
            Kind::Card => b"card",
            Kind::Info => b"info",
            Kind::Body => b"body",
        }
    }
}

pub struct Keys {
    cipher: XChaCha20Poly1305,
    /// Shows the server that this person has the invitation.
    pub proof: String,
    /// What the server keeps to check it.
    pub lock: String,
}
impl Keys {
    /// Takes about a tenth of a second and 64 MB, so that trying every secret isn't worth it.
    pub fn new(secret: &str) -> Self {
        let params = Params::new(64 * 1024, 3, 1, Some(64)).expect("valid parameters");
        let mut out = [0; 64];
        Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
            .hash_password_into(secret.as_bytes(), b"candyplay-room-1", &mut out)
            .expect("valid lengths");
        let (proof, key) = out.split_at(32);
        let proof = BASE64.encode(proof);
        Self {
            cipher: XChaCha20Poly1305::new_from_slice(key).expect("32 bytes"),
            lock: BASE64.encode(Sha256::digest(&proof)),
            proof,
        }
    }
    pub fn seal(&self, kind: Kind, value: &Value) -> String {
        let mut text = value.to_string().into_bytes();
        text.resize(text.len().next_multiple_of(BLOCK), b' ');
        let nonce: [u8; NONCE] = random();
        let payload = Payload {
            msg: &text,
            aad: kind.name(),
        };
        let sealed = self.cipher.encrypt(&nonce.into(), payload);
        let mut out = nonce.to_vec();
        out.extend(sealed.expect("a short text"));
        BASE64.encode(out)
    }
    /// None for anything that nobody with the invitation wrote.
    pub fn open<T: DeserializeOwned>(&self, kind: Kind, text: &str) -> Option<T> {
        let data = BASE64.decode(text).ok()?;
        let (nonce, sealed) = data.split_first_chunk::<NONCE>()?;
        let payload = Payload {
            msg: sealed,
            aad: kind.name(),
        };
        let text = self.cipher.decrypt(&(*nonce).into(), payload).ok()?;
        serde_json::from_slice(&text).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_the_invitation_opens_a_text_and_only_in_its_place() {
        let (ana, beto, other) = (
            Keys::new("K7MXQ2PA"),
            Keys::new("K7MXQ2PA"),
            Keys::new("K7MXQ2PB"),
        );
        let card = json!({"name": "Ana 🍬", "color": "#ff79a6"});
        let sealed = ana.seal(Kind::Card, &card);
        assert_eq!(beto.open::<Value>(Kind::Card, &sealed), Some(card.clone()));
        assert_eq!(other.open::<Value>(Kind::Card, &sealed), None);
        assert_eq!(beto.open::<Value>(Kind::Body, &sealed), None);
        assert_ne!(sealed, ana.seal(Kind::Card, &card));
        for broken in ["", "x", "AAAA", &sealed[..40], &sealed[1..]] {
            assert_eq!(beto.open::<Value>(Kind::Card, broken), None);
        }
        // What the server accepts, and a length that doesn't tell one name from another.
        assert!(sealed
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
        assert_eq!(
            sealed.len(),
            ana.seal(Kind::Card, &json!({"name": "Bo"})).len()
        );
        assert_eq!((ana.proof.len(), ana.lock.len()), (43, 43));
        assert_eq!((&ana.lock, &ana.proof), (&beto.lock, &beto.proof));
    }

    /// The page and the server's documents count on these same numbers.
    #[test]
    fn the_example_in_the_protocol_opens() {
        let keys = Keys::new("JKMNPQRS");
        let protocol = include_str!("../../../server/PROTOCOL.md");
        let example = |name| {
            let (_, rest) = protocol.split_once(name).expect("the example");
            let lines = rest.lines().take_while(|l| !l.starts_with("```"));
            lines.map(str::trim).collect::<String>()
        };
        assert!(example("\nproof  ").starts_with(&keys.proof));
        assert!(example("\nlock   ").starts_with(&keys.lock));
        assert_eq!(
            keys.open::<Value>(Kind::Card, &example("\ncard   ")),
            Some(json!({"name": "Ana", "color": "#ff79a6"}))
        );
    }

    #[test]
    fn secrets_use_the_whole_alphabet() {
        let all: String = (0..200).map(|_| new_secret()).collect();
        assert_eq!(all.len(), 1600);
        assert!(all.bytes().all(|b| ALPHABET.contains(&b)));
        assert!(ALPHABET.iter().all(|b| all.as_bytes().contains(b)));
    }
}
