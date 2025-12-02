use blst::min_pk::SecretKey;
use rand_core::OsRng;
use rand_core::RngCore;
use std::time::Instant;

use crate::N;

pub fn bls12381_signing_keys_benchmarks() -> u128 {
    let mut ikm = [0u8; 32];
    let mut rng = OsRng;

    rng.fill_bytes(&mut ikm);

    let sk = SecretKey::key_gen(&ikm, &[]).unwrap();

    let message: &[u8] = b"benchmark message";

    let start = Instant::now();

    for _ in 0..N {
        let _sig = sk.sign(message, &[], &[]);
    }

    start.elapsed().as_millis()
}