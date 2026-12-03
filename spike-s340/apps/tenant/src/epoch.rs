use std::sync::atomic::{AtomicU64, Ordering};

use base64::Engine;
use hmac::{Hmac, Mac};
use laravel::event::Event;
use sha2::Sha256;

static EPOCH: AtomicU64 = AtomicU64::new(1);

const KEY: &[u8] = b"s340-tenant-token-key";

pub fn current() -> u64 {
    EPOCH.load(Ordering::SeqCst)
}

pub fn bump() -> u64 {
    EPOCH.fetch_add(1, Ordering::SeqCst) + 1
}

/// `user.epoch.signature`, HMAC-SHA256 over `user.epoch`.
pub fn sign(user_id: u64, epoch: u64) -> String {
    let payload = format!("{user_id}.{epoch}");
    let signature = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(mac(payload.as_bytes()));

    format!("{payload}.{signature}")
}

/// The user and epoch a token was signed at, or `None` when its signature is bad.
pub fn verify(token: &str) -> Option<(u64, u64)> {
    let (payload, signature) = token.rsplit_once('.')?;
    let (user_id, epoch) = payload.split_once('.')?;

    if base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(mac(payload.as_bytes())) != signature {
        return None;
    }

    Some((user_id.parse().ok()?, epoch.parse().ok()?))
}

fn mac(payload: &[u8]) -> hmac::digest::Output<Hmac<Sha256>> {
    let mut mac = Hmac::<Sha256>::new_from_slice(KEY).expect("any key length is accepted");
    mac.update(payload);

    mac.finalize().into_bytes()
}

/// The push half of R11. `immediately` publishes without a queue worker.
#[derive(Event)]
#[event(broadcast(private = "tenant-epoch.{tenant}", immediately))]
pub struct EntitlementChanged {
    pub tenant: u64,
    pub epoch: u64,
}

#[cfg(test)]
mod tests {
    use super::{sign, verify};

    #[test]
    fn a_signed_token_verifies_and_a_tampered_one_does_not() {
        assert_eq!(verify(&sign(1, 7)), Some((1, 7)));
        assert_eq!(verify("1.7.not-a-signature"), None);
        assert_eq!(verify(&sign(1, 7).replace("1.7", "1.8")), None);
    }
}
