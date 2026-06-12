use zeroize::Zeroize;

#[derive(Clone)]
pub struct SecureVec(Vec<u8>);

impl SecureVec {
    pub fn new(data: Vec<u8>) -> Self {
        Self(data)
    }

    pub fn expose(&self) -> &[u8] {
        &self.0
    }
}

impl Drop for SecureVec {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

#[derive(Zeroize)]
#[zeroize(drop)]
pub struct MasterKey(pub [u8; 32]);

impl MasterKey {
    pub fn new(key: [u8; 32]) -> Self {
        Self(key)
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}
