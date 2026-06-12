CREATE TABLE IF NOT EXISTS groups (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    parent_id TEXT,
    icon TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    FOREIGN KEY(parent_id) REFERENCES groups(id) ON DELETE CASCADE
);
INSERT INTO groups VALUES ('test-id','测试分组',NULL,NULL,1234567890,1234567890);
SELECT * FROM groups;
