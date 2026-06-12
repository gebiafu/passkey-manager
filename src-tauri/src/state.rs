use std::sync::Mutex;
use crate::crypto::secure_mem::MasterKey;

pub struct AppState {
    pub master_key: Mutex<Option<MasterKey>>,
    pub vault_path: Mutex<Option<String>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            master_key: Mutex::new(None),
            vault_path: Mutex::new(None),
        }
    }

    pub fn is_unlocked(&self) -> bool {
        self.master_key.lock().unwrap().is_some()
    }

    pub fn lock(&self) {
        *self.master_key.lock().unwrap() = None;
        *self.vault_path.lock().unwrap() = None;
    }
}
