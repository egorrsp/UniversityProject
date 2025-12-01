use secp256k1::Secp256k1;
use secp256k1::rand::rngs::OsRng;
use std::time::Instant;

use crate::N;

pub fn secp256k1_generate_keypairs_benchmarks() -> u128 {
    let secp = Secp256k1::new();
    let mut rng = OsRng;

    let start = Instant::now();

    for _ in 0..N {
        let _ = secp.generate_keypair(&mut rng);
    }

    start.elapsed().as_millis()
}