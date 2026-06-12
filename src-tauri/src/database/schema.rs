use anyhow::Result;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Group {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub icon: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub group_id: String,
    pub title: String,
    pub username: Option<String>,
    pub password: String,
    pub url: Option<String>,
    pub notes: Option<String>,
    pub tags: Option<String>,
    pub icon: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_used_at: Option<i64>,
    pub usage_count: i32,
    pub favorite: bool,
    pub deleted: bool,
    pub deleted_at: Option<i64>,
}

pub fn init_schema(db: &Connection) -> Result<()> {
    db.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS groups (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            parent_id TEXT,
            icon TEXT,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL,
            FOREIGN KEY(parent_id) REFERENCES groups(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS entries (
            id TEXT PRIMARY KEY,
            group_id TEXT NOT NULL,
            title TEXT NOT NULL,
            username TEXT,
            password TEXT NOT NULL,
            url TEXT,
            notes TEXT,
            tags TEXT,
            icon TEXT,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL,
            last_used_at INTEGER,
            usage_count INTEGER DEFAULT 0,
            favorite INTEGER DEFAULT 0,
            deleted INTEGER DEFAULT 0,
            deleted_at INTEGER,
            FOREIGN KEY(group_id) REFERENCES groups(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS metadata (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_entries_group ON entries(group_id);
        CREATE INDEX IF NOT EXISTS idx_entries_title ON entries(title);
        CREATE INDEX IF NOT EXISTS idx_entries_deleted ON entries(deleted);
        ",
    )?;

    // 迁移：添加新字段（如果不存在）
    migrate_schema(db)?;

    Ok(())
}

pub fn migrate_schema(db: &Connection) -> Result<()> {
    // 检查并添加 icon 字段到 entries 表
    let has_icon: bool = db
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('entries') WHERE name='icon'",
            [],
            |row| row.get::<_, i32>(0),
        )
        .unwrap_or(0) > 0;

    if !has_icon {
        db.execute("ALTER TABLE entries ADD COLUMN icon TEXT", [])?;
    }

    // 检查并添加 deleted 字段
    let has_deleted: bool = db
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('entries') WHERE name='deleted'",
            [],
            |row| row.get::<_, i32>(0),
        )
        .unwrap_or(0) > 0;

    if !has_deleted {
        db.execute("ALTER TABLE entries ADD COLUMN deleted INTEGER DEFAULT 0", [])?;
    }

    // 检查并添加 deleted_at 字段
    let has_deleted_at: bool = db
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('entries') WHERE name='deleted_at'",
            [],
            |row| row.get::<_, i32>(0),
        )
        .unwrap_or(0) > 0;

    if !has_deleted_at {
        db.execute("ALTER TABLE entries ADD COLUMN deleted_at INTEGER", [])?;
    }

    // 创建 settings 表（如果不存在）
    db.execute(
        "CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        )",
        [],
    )?;

    Ok(())
}
