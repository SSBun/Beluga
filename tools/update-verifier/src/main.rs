use base64::{engine::general_purpose::STANDARD, Engine};
use minisign_verify::{PublicKey, Signature};
use std::{env, error::Error, fs, process};

fn decoded_file(path: &str) -> Result<String, Box<dyn Error>> {
    let encoded = fs::read_to_string(path)?;
    Ok(String::from_utf8(STANDARD.decode(encoded.trim())?)?)
}

fn verify() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    if !(3..=4).contains(&args.len()) {
        return Err("usage: beluga-update-verifier <public-key-file> <signature-file> <archive> [version]".into());
    }
    let key = PublicKey::decode(&decoded_file(&args[0])?)?;
    let signature = Signature::decode(&decoded_file(&args[1])?)?;
    key.verify(&fs::read(&args[2])?, &signature, false)?;
    if let Some(expected) = args.get(3) {
        let version = signature.trusted_comment().split('\t')
            .find_map(|field| field.strip_prefix("version:"));
        if version != Some(expected.as_str()) {
            return Err("the signature does not bind this archive to the release version".into());
        }
    }
    println!("Update archive signature verified.");
    Ok(())
}

fn main() {
    if let Err(error) = verify() {
        eprintln!("Update signature verification failed: {error}");
        process::exit(1);
    }
}
