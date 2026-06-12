use anyhow::Result;
use chrono::Utc;
use uuid::Uuid;
use crate::database::schema::{Entry, Group};
use rusqlite::{params, Connection};

impl Group {
    pub fn create(db: &Connection, name: String, parent_id: Option<String>) -> Result<Self> {
        let now = Utc::now().timestamp();
        let group = Self {
            id: Uuid::new_v4().to_string(),
            name,
            parent_id,
            icon: None,
            created_at: now,
            updated_at: now,
        };

        db.execute(
            "INSERT INTO groups (id, name, parent_id, icon, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![group.id, group.name, group.parent_id, group.icon, group.created_at, group.updated_at],
        )?;

        Ok(group)
    }

    pub fn update(db: &Connection, id: &str, name: String) -> Result<()> {
        let now = Utc::now().timestamp();
        db.execute(
            "UPDATE groups SET name = ?1, updated_at = ?2 WHERE id = ?3",
            params![name, now, id],
        )?;
        Ok(())
    }

    pub fn delete(db: &Connection, id: &str, default_group_id: &str) -> Result<()> {
        // 将该分组下的所有密码移动到默认分组
        db.execute(
            "UPDATE entries SET group_id = ?1 WHERE group_id = ?2",
            params![default_group_id, id],
        )?;

        // 删除分组
        db.execute("DELETE FROM groups WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn list_all(db: &Connection) -> Result<Vec<Self>> {
        let mut stmt = db.prepare("SELECT id, name, parent_id, icon, created_at, updated_at FROM groups ORDER BY name")?;
        let groups = stmt.query_map([], |row| {
            Ok(Group {
                id: row.get(0)?,
                name: row.get(1)?,
                parent_id: row.get(2)?,
                icon: row.get(3)?,
                created_at: row.get(4)?,
                updated_at: row.get(5)?,
            })
        })?;

        groups.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }
}

impl Entry {
    pub fn create(db: &Connection, group_id: String, title: String, username: Option<String>, password: String) -> Result<Self> {
        let now = Utc::now().timestamp();
        let entry = Self {
            id: Uuid::new_v4().to_string(),
            group_id,
            title,
            username,
            password,
            url: None,
            notes: None,
            tags: None,
            icon: None,
            created_at: now,
            updated_at: now,
            last_used_at: None,
            usage_count: 0,
            favorite: false,
            deleted: false,
            deleted_at: None,
        };

        db.execute(
            "INSERT INTO entries (id, group_id, title, username, password, url, notes, tags, icon, created_at, updated_at, last_used_at, usage_count, favorite, deleted, deleted_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            params![entry.id, entry.group_id, entry.title, entry.username, entry.password, entry.url, entry.notes, entry.tags, entry.icon,
                    entry.created_at, entry.updated_at, entry.last_used_at, entry.usage_count, entry.favorite as i32, entry.deleted as i32, entry.deleted_at],
        )?;

        Ok(entry)
    }

    pub fn list_by_group(db: &Connection, group_id: &str) -> Result<Vec<Self>> {
        let mut stmt = db.prepare(
            "SELECT id, group_id, title, username, password, url, notes, tags, icon, created_at, updated_at, last_used_at, usage_count, favorite, deleted, deleted_at
             FROM entries WHERE group_id = ?1 AND deleted = 0 ORDER BY title"
        )?;

        let entries = stmt.query_map([group_id], |row| {
            Ok(Entry {
                id: row.get(0)?,
                group_id: row.get(1)?,
                title: row.get(2)?,
                username: row.get(3)?,
                password: row.get(4)?,
                url: row.get(5)?,
                notes: row.get(6)?,
                tags: row.get(7)?,
                icon: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
                last_used_at: row.get(11)?,
                usage_count: row.get(12)?,
                favorite: row.get::<_, i32>(13)? != 0,
                deleted: row.get::<_, i32>(14)? != 0,
                deleted_at: row.get(15)?,
            })
        })?;

        entries.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn search(db: &Connection, query: &str) -> Result<Vec<Self>> {
        let pattern = format!("%{}%", query);
        let mut stmt = db.prepare(
            "SELECT id, group_id, title, username, password, url, notes, tags, icon, created_at, updated_at, last_used_at, usage_count, favorite, deleted, deleted_at
             FROM entries WHERE (title LIKE ?1 OR username LIKE ?1 OR url LIKE ?1) AND deleted = 0 ORDER BY usage_count DESC, title"
        )?;

        let entries = stmt.query_map([&pattern], |row| {
            Ok(Entry {
                id: row.get(0)?,
                group_id: row.get(1)?,
                title: row.get(2)?,
                username: row.get(3)?,
                password: row.get(4)?,
                url: row.get(5)?,
                notes: row.get(6)?,
                tags: row.get(7)?,
                icon: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
                last_used_at: row.get(11)?,
                usage_count: row.get(12)?,
                favorite: row.get::<_, i32>(13)? != 0,
                deleted: row.get::<_, i32>(14)? != 0,
                deleted_at: row.get(15)?,
            })
        })?;

        entries.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn list_trash(db: &Connection) -> Result<Vec<Self>> {
        let mut stmt = db.prepare(
            "SELECT id, group_id, title, username, password, url, notes, tags, icon, created_at, updated_at, last_used_at, usage_count, favorite, deleted, deleted_at
             FROM entries WHERE deleted = 1 ORDER BY deleted_at DESC"
        )?;

        let entries = stmt.query_map([], |row| {
            Ok(Entry {
                id: row.get(0)?,
                group_id: row.get(1)?,
                title: row.get(2)?,
                username: row.get(3)?,
                password: row.get(4)?,
                url: row.get(5)?,
                notes: row.get(6)?,
                tags: row.get(7)?,
                icon: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
                last_used_at: row.get(11)?,
                usage_count: row.get(12)?,
                favorite: row.get::<_, i32>(13)? != 0,
                deleted: row.get::<_, i32>(14)? != 0,
                deleted_at: row.get(15)?,
            })
        })?;

        entries.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn move_to_trash(db: &Connection, id: &str) -> Result<()> {
        let now = Utc::now().timestamp();
        db.execute(
            "UPDATE entries SET deleted = 1, deleted_at = ?1 WHERE id = ?2",
            params![now, id],
        )?;
        Ok(())
    }

    pub fn restore(db: &Connection, id: &str) -> Result<()> {
        db.execute(
            "UPDATE entries SET deleted = 0, deleted_at = NULL WHERE id = ?1",
            params![id],
        )?;
        Ok(())
    }

    pub fn permanent_delete(db: &Connection, id: &str) -> Result<()> {
        db.execute("DELETE FROM entries WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn cleanup_old_trash(db: &Connection, days: i64) -> Result<usize> {
        let cutoff = Utc::now().timestamp() - (days * 24 * 60 * 60);
        let count = db.execute(
            "DELETE FROM entries WHERE deleted = 1 AND deleted_at < ?1",
            params![cutoff],
        )?;
        Ok(count)
    }
}
