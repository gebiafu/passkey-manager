use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Vault is locked")]
    VaultLocked,

    #[error("Vault already unlocked")]
    AlreadyUnlocked,

    #[error("Invalid password")]
    InvalidPassword,

    #[error("Vault not found")]
    VaultNotFound,

    #[error("Database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Crypto error: {0}")]
    Crypto(String),

    #[error("{0}")]
    Other(#[from] anyhow::Error),
}

impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
