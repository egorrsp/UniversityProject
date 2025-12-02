mod generate_keypair;
mod signing_keys;

const N: usize = 10_000;

fn main() {

    println!("Running secp256k1 keypair generation benchmark…");

    let mut ms = generate_keypair::secp256k1_generate_keypairs_benchmarks();
    println!("Time: {} ms for {} iterations", ms, N);
    println!("Per op: {} ns/op", (ms as f64 / N as f64) * 10_000.0 );


    println!("Running ed25519 keypair generation benchmark…");

    ms = generate_keypair::ed25519_generate_keypairs_benchmarks();
    println!("Time: {} ms for {} iterations", ms, N);
    println!("Per op: {} ns/op", (ms as f64 / N as f64) * 10_000.0);


    println!("Running BLS keypair generation benchmark…");

    ms = generate_keypair::bls12381_generate_keypairs_benchmarks();
    println!("Time: {} ms for {} iterations", ms, N);
    println!("Per op: {} ns/op", (ms as f64 / N as f64) * 10_000.0);


    println!("All generation benchmarks completed.\nStarted to run signing and verification benchmarks.");
    println!("-----------------------");


    println!("Running ed25519 keypair generation benchmark…");

    ms = signing_keys::ed25519_signing_keys_benchmarks();
    println!("Time: {} ms for {} iterations", ms, N);


    println!("Running secp256k1 keypair generation benchmark…");

    ms = signing_keys::secp256k1_signing_keys_benchmarks();
    println!("Time: {} ms for {} iterations", ms, N);

    println!("Running BLS keypair generation benchmark…");

    ms = signing_keys::bls12381_signing_keys_benchmarks();
    println!("Time: {} ms for {} iterations", ms, N);
}
