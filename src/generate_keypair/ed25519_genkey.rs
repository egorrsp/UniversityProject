use ed25519_dalek::SigningKey;
use rand::rngs::OsRng;
use std::time::Instant;

use crate::N;

pub fn ed25519_generate_keypairs_benchmarks() -> u128 {
    let mut rng = OsRng;
    let start = Instant::now();

    for _ in 0..N {
        let sk = SigningKey::generate(&mut rng);
        let _pk = sk.verifying_key();
    }

    start.elapsed().as_millis()
}