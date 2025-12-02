use secp256k1::{Message, Secp256k1};
use secp256k1::rand::rngs::OsRng;
use sha2::{Digest, Sha256};
use std::time::Instant;

use crate::N;

pub fn secp256k1_signing_keys_benchmarks() -> u128 {
    let secp = Secp256k1::new();
    let mut rng = OsRng;

    let (secret_key, _public_key) = secp.generate_keypair(&mut rng);

    let msg: &[u8] = b"benchmark massage";

    let digest = Sha256::digest(msg);
    let message = Message::from_digest_slice(&digest).expect("Need 32 bytes");

    let start = Instant::now();

    for _ in 0..N {
        let _sig = secp.sign_ecdsa(&Message::from(message), &secret_key);
    }

    start.elapsed().as_millis()
}