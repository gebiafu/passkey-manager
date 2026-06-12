use anyhow::Result;

#[cfg(target_os = "windows")]
pub fn is_available() -> bool {
    use windows::Security::Credentials::UI::UserConsentVerifier;

    match UserConsentVerifier::CheckAvailabilityAsync() {
        Ok(async_op) => {
            match async_op.get() {
                Ok(availability) => {
                    use windows::Security::Credentials::UI::UserConsentVerifierAvailability;
                    availability == UserConsentVerifierAvailability::Available
                },
                Err(_) => false,
            }
        },
        Err(_) => false,
    }
}

#[cfg(target_os = "windows")]
pub async fn authenticate() -> Result<bool> {
    use windows::core::HSTRING;
    use windows::Security::Credentials::UI::*;

    let message = HSTRING::from("Unlock password vault");

    let async_op = UserConsentVerifier::RequestVerificationAsync(&message)?;
    let result = async_op.get()?;

    Ok(result == UserConsentVerificationResult::Verified)
}

#[cfg(target_os = "windows")]
pub fn store_key(vault_path: &str, key: &[u8; 32]) -> Result<()> {
    use windows::Security::Credentials::*;
    use windows::core::HSTRING;

    let vault = PasswordVault::new()?;
    let resource = HSTRING::from("PasskeyManager");
    let username = HSTRING::from(vault_path);
    let password = HSTRING::from(base64_encode(key));

    let credential = PasswordCredential::CreatePasswordCredential(&resource, &username, &password)?;
    vault.Add(&credential)?;

    Ok(())
}

#[cfg(target_os = "windows")]
pub fn retrieve_key(vault_path: &str) -> Result<Option<[u8; 32]>> {
    use windows::Security::Credentials::*;
    use windows::core::HSTRING;

    let vault = PasswordVault::new()?;
    let resource = HSTRING::from("PasskeyManager");
    let username = HSTRING::from(vault_path);

    match vault.Retrieve(&resource, &username) {
        Ok(credential) => {
            credential.RetrievePassword()?;
            let password = credential.Password()?.to_string();
            let key = base64_decode(&password)?;
            Ok(Some(key))
        },
        Err(_) => Ok(None),
    }
}

#[cfg(target_os = "windows")]
pub fn remove_key(vault_path: &str) -> Result<()> {
    use windows::Security::Credentials::*;
    use windows::core::HSTRING;

    let vault = PasswordVault::new()?;
    let resource = HSTRING::from("PasskeyManager");
    let username = HSTRING::from(vault_path);

    if let Ok(credential) = vault.Retrieve(&resource, &username) {
        vault.Remove(&credential)?;
    }

    Ok(())
}

#[cfg(target_os = "windows")]
fn base64_encode(data: &[u8]) -> String {
    use base64::{Engine as _, engine::general_purpose};
    general_purpose::STANDARD.encode(data)
}

#[cfg(target_os = "windows")]
fn base64_decode(s: &str) -> Result<[u8; 32]> {
    use base64::{Engine as _, engine::general_purpose};
    let bytes = general_purpose::STANDARD.decode(s)?;
    if bytes.len() != 32 {
        anyhow::bail!("Invalid key length");
    }
    let mut key = [0u8; 32];
    key.copy_from_slice(&bytes);
    Ok(key)
}

#[cfg(not(target_os = "windows"))]
pub fn is_available() -> bool {
    false
}

#[cfg(not(target_os = "windows"))]
pub async fn authenticate() -> Result<bool> {
    Ok(false)
}

#[cfg(not(target_os = "windows"))]
pub fn store_key(_vault_path: &str, _key: &[u8; 32]) -> Result<()> {
    anyhow::bail!("Windows Hello not available on this platform")
}

#[cfg(not(target_os = "windows"))]
pub fn retrieve_key(_vault_path: &str) -> Result<Option<[u8; 32]>> {
    Ok(None)
}

#[cfg(not(target_os = "windows"))]
pub fn remove_key(_vault_path: &str) -> Result<()> {
    Ok(())
}
