use ed25519_dalek::{SigningKey, Signer};

use rand::rngs::OsRng;
use std::time::Instant;

use crate::N;

pub fn ed25519_signing_keys_benchmarks() -> u128 {
    let mut rng = OsRng;

    let keypair = SigningKey::generate(&mut rng);

    let message: &[u8] = b"benchmark message";

    let start = Instant::now();

    for _ in 0..N {
        let _sig = keypair.sign(message);
    }

    start.elapsed().as_millis()
}