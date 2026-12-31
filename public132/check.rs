use minisign_verify::{PublicKey,Signature};
use std::{env,fs};
fn main() {
    let args:Vec<String> = env::args().collect();
    let key = PublicKey::from_file(&args[1]).expect("public key");
    let signature = Signature::from_file(&args[2]).expect("signature");
    let package = fs::read(&args[3]).expect("setup");
    key.verify(&package, &signature, true).expect("installer verification failed");
    println!("Valid signature ({} bytes)", package.len());
}