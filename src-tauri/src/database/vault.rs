use anyhow::{Context, Result, bail};
use std::fs;
use std::path::Path;
use crate::crypto::{cipher, kdf};

const MAGIC: &[u8; 4] = b"PKEY";
const VERSION: u16 = 1;
const HEADER_SIZE: usize = 256;

#[derive(Debug)]
pub struct VaultFile {
    pub salt: [u8; kdf::SALT_SIZE],
    pub nonce: [u8; cipher::NONCE_SIZE],
    pub encrypted_data: Vec<u8>,
}

impl VaultFile {
    pub fn create(plaintext: &[u8], key: &[u8; 32], salt: [u8; kdf::SALT_SIZE]) -> Result<Self> {
        let (encrypted_data, nonce) = cipher::encrypt(key, plaintext)?;

        Ok(Self {
            salt,
            nonce,
            encrypted_data,
        })
    }

    pub fn write_to_file(&self, path: &Path) -> Result<()> {
        let mut header = vec![0u8; HEADER_SIZE];

        header[0..4].copy_from_slice(MAGIC);
        header[4..6].copy_from_slice(&VERSION.to_le_bytes());
        header[6..22].copy_from_slice(&self.salt);
        header[22..34].copy_from_slice(&self.nonce);

        let mut file_data = header;
        file_data.extend_from_slice(&self.encrypted_data);

        fs::write(path, file_data).context("Failed to write vault file")?;
        Ok(())
    }

    pub fn read_from_file(path: &Path) -> Result<Self> {
        let file_data = fs::read(path).context("Failed to read vault file")?;

        if file_data.len() < HEADER_SIZE {
            bail!("Invalid vault file: too short");
        }

        if &file_data[0..4] != MAGIC {
            bail!("Invalid vault file: wrong magic number");
        }

        let version = u16::from_le_bytes([file_data[4], file_data[5]]);
        if version != VERSION {
            bail!("Unsupported vault version: {}", version);
        }

        let mut salt = [0u8; kdf::SALT_SIZE];
        salt.copy_from_slice(&file_data[6..22]);

        let mut nonce = [0u8; cipher::NONCE_SIZE];
        nonce.copy_from_slice(&file_data[22..34]);

        let encrypted_data = file_data[HEADER_SIZE..].to_vec();

        Ok(Self {
            salt,
            nonce,
            encrypted_data,
        })
    }

    pub fn decrypt(&self, key: &[u8; 32]) -> Result<Vec<u8>> {
        cipher::decrypt(key, &self.nonce, &self.encrypted_data)
    }
}

pub struct Vault {
    pub db: rusqlite::Connection,
}

impl Vault {
    pub fn create_new() -> Result<Self> {
        let db = rusqlite::Connection::open_in_memory()?;
        crate::database::schema::init_schema(&db)?;
        Ok(Self { db })
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        let db = rusqlite::Connection::open_in_memory()?;
        db.execute_batch(&String::from_utf8_lossy(data))?;
        crate::database::schema::migrate_schema(&db)?;
        Ok(Self { db })
    }

    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let mut sql = String::new();
        let mut stmt = self.db.prepare("SELECT sql FROM sqlite_master WHERE sql NOT NULL")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;

        for row in rows {
            sql.push_str(&row?);
            sql.push_str(";\n");
        }

        let tables = ["groups", "entries", "metadata"];
        for table in &tables {
            let mut stmt = self.db.prepare(&format!("SELECT * FROM {}", table))?;
            let cols = stmt.column_count();
            let mut rows = stmt.query([])?;

            while let Some(row) = rows.next()? {
                sql.push_str(&format!("INSERT INTO {} VALUES (", table));
                for i in 0..cols {
                    if i > 0 {
                        sql.push(',');
                    }
                    let val: rusqlite::types::Value = row.get(i)?;
                    match val {
                        rusqlite::types::Value::Null => sql.push_str("NULL"),
                        rusqlite::types::Value::Integer(n) => sql.push_str(&n.to_string()),
                        rusqlite::types::Value::Real(f) => sql.push_str(&f.to_string()),
                        rusqlite::types::Value::Text(s) => {
                            sql.push('\'');
                            sql.push_str(&s.replace('\'', "''"));
                            sql.push('\'');
                        }
                        rusqlite::types::Value::Blob(b) => {
                            sql.push_str("X'");
                            for byte in b {
                                sql.push_str(&format!("{:02X}", byte));
                            }
                            sql.push('\'');
                        }
                    }
                }
                sql.push_str(");\n");
            }
        }

        Ok(sql.into_bytes())
    }
}
