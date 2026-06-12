use std::path::PathBuf;
use tauri::{State, AppHandle};
use crate::crypto::{kdf, secure_mem::MasterKey};
use crate::database::{Vault, VaultFile, Entry, Group};
use crate::error::AppError;
use crate::state::AppState;
use std::fs::OpenOptions;
use std::io::Write;

type Result<T> = std::result::Result<T, AppError>;

fn log_to_file(msg: &str) {
    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("C:\\Users\\Gebiafu\\passkey-debug.log")
    {
        let _ = writeln!(file, "{}", msg);
    }
}

fn load_vault(state: &State<AppState>) -> Result<Vault> {
    let path = state.vault_path.lock().unwrap();
    let path = path.as_ref().ok_or(AppError::VaultLocked)?;

    let key = state.master_key.lock().unwrap();
    let key = key.as_ref().ok_or(AppError::VaultLocked)?;

    let vault_file = VaultFile::read_from_file(&PathBuf::from(path))?;
    let vault_data = vault_file.decrypt(key.as_bytes())?;
    Vault::from_bytes(&vault_data).map_err(|e| AppError::Other(e))
}

fn save_vault_with_db(state: &State<AppState>, vault: Vault) -> Result<()> {
    log_to_file("=== 保存数据库 ===");

    log_to_file("步骤1: 转换为字节...");
    let vault_data = vault.to_bytes()?;
    log_to_file(&format!("数据大小: {} bytes", vault_data.len()));
    log_to_file(&format!("SQL内容: {}", String::from_utf8_lossy(&vault_data)));

    log_to_file("步骤2: 获取密钥...");
    let key = state.master_key.lock().unwrap();
    let key = key.as_ref().ok_or(AppError::VaultLocked)?;

    log_to_file("步骤3: 获取路径...");
    let path = state.vault_path.lock().unwrap();
    let path = path.as_ref().ok_or(AppError::VaultLocked)?;

    log_to_file("步骤4: 读取旧文件...");
    let vault_file = VaultFile::read_from_file(&PathBuf::from(path))?;

    log_to_file("步骤5: 加密数据...");
    let (encrypted_data, nonce) = crate::crypto::cipher::encrypt(key.as_bytes(), &vault_data)?;
    log_to_file(&format!("加密后大小: {} bytes", encrypted_data.len()));

    let new_vault_file = VaultFile {
        salt: vault_file.salt,
        nonce,
        encrypted_data,
    };

    log_to_file("步骤6: 写入文件...");
    new_vault_file.write_to_file(&PathBuf::from(path))?;
    log_to_file("保存成功\n");

    Ok(())
}

#[tauri::command]
pub fn create_vault(
    path: String,
    password: String,
    state: State<AppState>,
) -> Result<()> {
    log_to_file(&format!("=== 创建密码库 ==="));
    log_to_file(&format!("路径: {}", path));
    log_to_file(&format!("密码: {}", password));
    log_to_file(&format!("密码长度: {}", password.len()));

    log_to_file("步骤1: 创建新 Vault...");
    let vault = Vault::create_new()?;

    log_to_file("步骤2: 转换为字节...");
    let vault_data = vault.to_bytes()?;

    log_to_file("步骤3: 生成 salt...");
    let salt = kdf::generate_salt();

    log_to_file("步骤4: 派生密钥...");
    let key = kdf::derive_key(&password, &salt)?;

    log_to_file("步骤5: 创建加密文件...");
    let vault_file = VaultFile::create(&vault_data, &key, salt)?;

    log_to_file("步骤6: 写入文件...");
    vault_file.write_to_file(&PathBuf::from(&path))?;

    log_to_file("步骤7: 更新状态...");
    *state.master_key.lock().unwrap() = Some(MasterKey::new(key));
    *state.vault_path.lock().unwrap() = Some(path);

    log_to_file("创建成功\n");
    Ok(())
}

#[tauri::command]
pub fn unlock_vault(
    path: String,
    password: String,
    state: State<AppState>,
) -> Result<()> {
    log_to_file(&format!("=== 解锁密码库 ==="));
    log_to_file(&format!("路径: {}", path));
    log_to_file(&format!("密码: {}", password));
    log_to_file(&format!("密码长度: {}", password.len()));

    let vault_file = VaultFile::read_from_file(&PathBuf::from(&path))?;
    let key = kdf::derive_key(&password, &vault_file.salt)?;

    let vault_data = vault_file.decrypt(&key)
        .map_err(|e| {
            log_to_file(&format!("解密失败: {:?}", e));
            AppError::InvalidPassword
        })?;

    let _vault = Vault::from_bytes(&vault_data)?;

    *state.master_key.lock().unwrap() = Some(MasterKey::new(key));
    *state.vault_path.lock().unwrap() = Some(path);

    log_to_file("解锁成功\n");
    Ok(())
}

#[tauri::command]
pub fn lock_vault(state: State<AppState>) -> Result<()> {
    if !state.is_unlocked() {
        return Err(AppError::VaultLocked);
    }

    state.lock();
    Ok(())
}

#[tauri::command]
pub fn is_unlocked(state: State<AppState>) -> bool {
    state.is_unlocked()
}

#[tauri::command]
pub fn create_group(
    name: String,
    parent_id: Option<String>,
    state: State<AppState>,
) -> Result<Group> {
    let mut vault = load_vault(&state)?;

    let group = Group::create(&vault.db, name, parent_id)
        .map_err(|e| AppError::Other(e))?;

    save_vault_with_db(&state, vault)?;

    Ok(group)
}

#[tauri::command]
pub fn update_group(
    id: String,
    name: String,
    state: State<AppState>,
) -> Result<()> {
    let vault = load_vault(&state)?;

    Group::update(&vault.db, &id, name)
        .map_err(|e| AppError::Other(e))?;

    save_vault_with_db(&state, vault)?;

    Ok(())
}

#[tauri::command]
pub fn delete_group(
    id: String,
    state: State<AppState>,
) -> Result<()> {
    let vault = load_vault(&state)?;

    // 获取所有分组，找到第一个不是要删除的分组作为默认分组
    let groups = Group::list_all(&vault.db)
        .map_err(|e| AppError::Other(e))?;

    let default_group = groups.iter()
        .find(|g| g.id != id)
        .ok_or_else(|| AppError::Other(anyhow::anyhow!("无法删除最后一个分组")))?;

    Group::delete(&vault.db, &id, &default_group.id)
        .map_err(|e| AppError::Other(e))?;

    save_vault_with_db(&state, vault)?;

    Ok(())
}

#[tauri::command]
pub fn list_groups(state: State<AppState>) -> Result<Vec<Group>> {
    let vault = load_vault(&state)?;

    Group::list_all(&vault.db)
        .map_err(|e| AppError::Other(e))
}

#[tauri::command]
pub fn create_entry(
    group_id: String,
    title: String,
    username: Option<String>,
    password: String,
    state: State<AppState>,
) -> Result<Entry> {
    let mut vault = load_vault(&state)?;

    let entry = Entry::create(&vault.db, group_id, title, username, password)
        .map_err(|e| AppError::Other(e))?;

    save_vault_with_db(&state, vault)?;

    Ok(entry)
}

#[tauri::command]
pub fn list_entries(group_id: String, state: State<AppState>) -> Result<Vec<Entry>> {
    let vault = load_vault(&state)?;

    Entry::list_by_group(&vault.db, &group_id)
        .map_err(|e| AppError::Other(e))
}

#[tauri::command]
pub fn search_entries(query: String, state: State<AppState>) -> Result<Vec<Entry>> {
    let vault = load_vault(&state)?;

    Entry::search(&vault.db, &query)
        .map_err(|e| AppError::Other(e))
}

#[tauri::command]
pub fn save_vault(state: State<AppState>) -> Result<()> {
    let vault = load_vault(&state)?;
    save_vault_with_db(&state, vault)?;
    Ok(())
}

#[tauri::command]
pub fn update_entry(
    id: String,
    title: Option<String>,
    username: Option<String>,
    password: Option<String>,
    url: Option<String>,
    notes: Option<String>,
    icon: Option<String>,
    state: State<AppState>,
) -> Result<()> {
    let vault = load_vault(&state)?;

    let mut query = String::from("UPDATE entries SET updated_at = ?1");
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = vec![Box::new(chrono::Utc::now().timestamp())];

    if let Some(t) = title {
        query.push_str(", title = ?");
        query.push_str(&(params.len() + 1).to_string());
        params.push(Box::new(t));
    }
    if let Some(u) = username {
        query.push_str(", username = ?");
        query.push_str(&(params.len() + 1).to_string());
        params.push(Box::new(u));
    }
    if let Some(p) = password {
        query.push_str(", password = ?");
        query.push_str(&(params.len() + 1).to_string());
        params.push(Box::new(p));
    }
    if let Some(url_val) = url {
        query.push_str(", url = ?");
        query.push_str(&(params.len() + 1).to_string());
        params.push(Box::new(url_val));
    }
    if let Some(n) = notes {
        query.push_str(", notes = ?");
        query.push_str(&(params.len() + 1).to_string());
        params.push(Box::new(n));
    }
    if let Some(i) = icon {
        query.push_str(", icon = ?");
        query.push_str(&(params.len() + 1).to_string());
        params.push(Box::new(i));
    }

    query.push_str(" WHERE id = ?");
    query.push_str(&(params.len() + 1).to_string());
    params.push(Box::new(id));

    let params_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|b| b.as_ref()).collect();
    vault.db.execute(&query, params_refs.as_slice())?;

    save_vault_with_db(&state, vault)?;

    Ok(())
}

#[tauri::command]
pub fn delete_entry(id: String, state: State<AppState>) -> Result<()> {
    let vault = load_vault(&state)?;

    Entry::move_to_trash(&vault.db, &id)
        .map_err(|e| AppError::Other(e))?;

    save_vault_with_db(&state, vault)?;

    Ok(())
}

#[tauri::command]
pub fn list_trash(state: State<AppState>) -> Result<Vec<Entry>> {
    let vault = load_vault(&state)?;

    Entry::list_trash(&vault.db)
        .map_err(|e| AppError::Other(e))
}

#[tauri::command]
pub fn restore_entry(id: String, state: State<AppState>) -> Result<()> {
    let vault = load_vault(&state)?;

    Entry::restore(&vault.db, &id)
        .map_err(|e| AppError::Other(e))?;

    save_vault_with_db(&state, vault)?;

    Ok(())
}

#[tauri::command]
pub fn permanent_delete_entry(id: String, state: State<AppState>) -> Result<()> {
    let vault = load_vault(&state)?;

    Entry::permanent_delete(&vault.db, &id)
        .map_err(|e| AppError::Other(e))?;

    save_vault_with_db(&state, vault)?;

    Ok(())
}

#[tauri::command]
pub fn cleanup_trash(state: State<AppState>) -> Result<usize> {
    let vault = load_vault(&state)?;

    let count = Entry::cleanup_old_trash(&vault.db, 30)
        .map_err(|e| AppError::Other(e))?;

    save_vault_with_db(&state, vault)?;

    Ok(count)
}

#[tauri::command]
pub fn generate_password(options: crate::password_gen::GeneratorOptions) -> Result<String> {
    crate::password_gen::generate_password(&options)
        .map_err(|e| AppError::Other(e))
}

#[tauri::command]
pub fn calculate_password_strength(password: String) -> u8 {
    crate::password_gen::calculate_strength(&password)
}

#[tauri::command]
pub fn is_windows_hello_available() -> bool {
    crate::auth::is_available()
}

#[tauri::command]
pub async fn authenticate_windows_hello() -> Result<bool> {
    crate::auth::authenticate().await
        .map_err(|e| AppError::Other(e))
}

#[tauri::command]
pub fn store_windows_hello_key(vault_path: String, state: State<AppState>) -> Result<()> {
    let key = state.master_key.lock().unwrap();
    let key = key.as_ref().ok_or(AppError::VaultLocked)?;

    crate::auth::store_key(&vault_path, key.as_bytes())
        .map_err(|e| AppError::Other(e))
}

#[tauri::command]
pub fn unlock_vault_with_windows_hello(
    path: String,
    state: State<AppState>,
) -> Result<()> {
    let key = crate::auth::retrieve_key(&path)
        .map_err(|e| AppError::Other(e))?
        .ok_or(AppError::Other(anyhow::anyhow!("No stored key found")))?;

    let vault_file = VaultFile::read_from_file(&PathBuf::from(&path))?;
    let vault_data = vault_file.decrypt(&key)
        .map_err(|_| AppError::InvalidPassword)?;

    let _vault = Vault::from_bytes(&vault_data)?;

    *state.master_key.lock().unwrap() = Some(MasterKey::new(key));
    *state.vault_path.lock().unwrap() = Some(path);

    Ok(())
}

#[tauri::command]
pub fn remove_windows_hello_key(vault_path: String) -> Result<()> {
    crate::auth::remove_key(&vault_path)
        .map_err(|e| AppError::Other(e))
}

#[tauri::command]
pub fn copy_password_with_timeout(app: AppHandle, password: String, timeout_secs: u64) -> Result<()> {
    crate::system::copy_with_clear(app, password, timeout_secs)
        .map_err(|e| AppError::Other(e))
}

#[tauri::command]
pub fn auto_fill_password(username: Option<String>, password: String) -> Result<()> {
    crate::system::auto_fill(username.as_deref(), &password)
        .map_err(|e| AppError::Other(e))
}

#[tauri::command]
pub async fn fetch_website_icon(url: String) -> Result<String> {
    use url::Url;

    // 解析URL获取域名
    let parsed_url = Url::parse(&url)
        .or_else(|_| Url::parse(&format!("https://{}", url)))
        .map_err(|e| AppError::Other(anyhow::anyhow!("Invalid URL: {}", e)))?;

    let domain = parsed_url.host_str()
        .ok_or_else(|| AppError::Other(anyhow::anyhow!("No host in URL")))?;

    // 使用 favicon.im 服务获取更大尺寸的图标
    let icon_url = format!("https://favicon.im/{}?larger=true", domain);

    Ok(icon_url)
}

