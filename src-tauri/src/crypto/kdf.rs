use anyhow::Result;
use argon2::{Argon2, Algorithm, Version, Params};

pub const SALT_SIZE: usize = 16;

pub fn derive_key(password: &str, salt: &[u8; SALT_SIZE]) -> Result<[u8; 32]> {
    let params = Params::new(65536, 3, 4, Some(32))
        .map_err(|e| anyhow::anyhow!("Invalid Argon2 params: {:?}", e))?;

    let argon2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);

    let mut key = [0u8; 32];
    argon2
        .hash_password_into(password.as_bytes(), salt, &mut key)
        .map_err(|e| anyhow::anyhow!("Key derivation failed: {:?}", e))?;

    Ok(key)
}

pub fn generate_salt() -> [u8; SALT_SIZE] {
    use rand::RngCore;

    let mut salt = [0u8; SALT_SIZE];
    rand::thread_rng().fill_bytes(&mut salt);
    salt
}
