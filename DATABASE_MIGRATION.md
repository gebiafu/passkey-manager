# 数据库迁移说明

## 问题描述

升级到v0.3.0后，如果使用旧版本创建的vault文件，会出现以下错误：

```
加载密码失败：no such column: icon
```

## 原因

v0.3.0新增了以下数据库字段：
- `entries.icon` - 网站图标URL
- `entries.deleted` - 是否已删除（回收站）
- `entries.deleted_at` - 删除时间戳

旧的vault文件不包含这些字段，导致查询失败。

## 解决方案

### 自动迁移（推荐）

**已实现！** 应用已内置自动迁移功能。

**工作原理：**
1. 应用启动时检查数据库结构
2. 如果缺少新字段，自动添加
3. 无需用户手动操作

**迁移代码位置：** `src-tauri/src/database/schema.rs`

```rust
pub fn migrate_schema(db: &Connection) -> Result<()> {
    // 检查并添加 icon 字段
    if !has_column(db, "entries", "icon") {
        db.execute("ALTER TABLE entries ADD COLUMN icon TEXT", [])?;
    }

    // 检查并添加 deleted 字段
    if !has_column(db, "entries", "deleted") {
        db.execute("ALTER TABLE entries ADD COLUMN deleted INTEGER DEFAULT 0", [])?;
    }

    // 检查并添加 deleted_at 字段
    if !has_column(db, "entries", "deleted_at") {
        db.execute("ALTER TABLE entries ADD COLUMN deleted_at INTEGER", [])?;
    }

    Ok(())
}
```

### 使用方法

**对于旧vault文件：**
1. 直接使用密码解锁
2. 自动迁移会在后台执行
3. 解锁成功后，所有功能正常使用

**第一次解锁时会发生：**
- 检测到缺少字段
- 自动执行 `ALTER TABLE` 添加字段
- 设置默认值（icon=NULL, deleted=0, deleted_at=NULL）
- 保存更新后的数据库

### 验证迁移成功

**检查方法：**
1. 解锁vault
2. 查看密码列表（应该正常显示）
3. 尝试新功能：
   - 获取网站图标
   - 删除密码（移至回收站）
   - 打开回收站

**如果成功：**
- ✅ 密码列表正常显示
- ✅ 可以删除密码并在回收站中看到
- ✅ 可以获取网站图标

## 数据库版本历史

### v0.1.0 - 初始版本
```sql
CREATE TABLE entries (
    id TEXT PRIMARY KEY,
    group_id TEXT NOT NULL,
    title TEXT NOT NULL,
    username TEXT,
    password TEXT NOT NULL,
    url TEXT,
    notes TEXT,
    tags TEXT,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    last_used_at INTEGER,
    usage_count INTEGER DEFAULT 0,
    favorite INTEGER DEFAULT 0
);
```

### v0.3.0 - 新增字段
```sql
-- 新增字段
icon TEXT                      -- 网站图标URL
deleted INTEGER DEFAULT 0      -- 是否已删除
deleted_at INTEGER            -- 删除时间戳

-- 新增表
CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

-- 新增索引
CREATE INDEX idx_entries_deleted ON entries(deleted);
```

## 手动迁移（不推荐）

如果自动迁移失败，可以手动执行：

### 步骤1：备份vault文件
```bash
cp your-passwords.pkey your-passwords.pkey.backup
```

### 步骤2：手动添加字段

**使用SQLite工具：**
```bash
# 安装 sqlite3（如果没有）
# Windows: 下载 https://www.sqlite.org/download.html

# 解密vault（需要先实现解密工具）
# 这需要知道加密的nonce和salt...

# 或者通过应用内部迁移
```

**建议：**
不要手动迁移，让应用自动处理更安全。

## 兼容性

### 向前兼容
✅ **v0.3.0可以打开v0.1.0的vault**
- 自动迁移数据库
- 添加缺失字段
- 保留所有现有数据

### 向后兼容
❌ **v0.1.0无法打开v0.3.0的vault**
- 旧版本不识别新字段
- 会报错：`no such column: icon`

**建议：**
升级到v0.3.0后不要回退到旧版本。

## 迁移安全性

### 数据安全
- ✅ 迁移只添加字段，不删除数据
- ✅ 所有现有密码保持不变
- ✅ 加密密钥不变
- ✅ 迁移失败不会损坏原数据

### 备份建议
虽然迁移很安全，但仍建议：
1. 首次使用v0.3.0前备份vault文件
2. 测试解锁成功后再删除备份
3. 定期备份vault文件到安全位置

## 常见问题

### Q1: 迁移需要多久？
**A:** 即时完成（<1秒）
- 只是添加字段，不修改数据
- 即使有1000+密码也很快

### Q2: 迁移会丢失数据吗？
**A:** 不会
- 只添加新字段
- 不删除、不修改现有数据
- 所有密码、分组保持原样

### Q3: 可以回退到旧版本吗？
**A:** 不建议
- 迁移后的vault旧版本无法打开
- 如需回退，使用备份的旧vault文件

### Q4: 如何确认迁移成功？
**A:** 检查以下功能
1. 密码列表正常显示
2. 可以删除密码（移至回收站）
3. 可以查看回收站
4. 可以获取网站图标

### Q5: 迁移失败怎么办？
**A:** 检查错误信息
1. 查看应用日志
2. 确认vault文件未损坏
3. 尝试用备份文件
4. 联系技术支持

## 技术细节

### ALTER TABLE的工作原理
```sql
-- SQLite的ALTER TABLE ADD COLUMN
ALTER TABLE entries ADD COLUMN icon TEXT;

-- 执行后：
-- 1. 添加新列
-- 2. 所有现有行的新列值为NULL
-- 3. 新插入的行可以设置该列
-- 4. 不影响现有数据
```

### 检查字段是否存在
```rust
let has_column: bool = db
    .query_row(
        "SELECT COUNT(*) FROM pragma_table_info('entries') WHERE name='icon'",
        [],
        |row| row.get::<_, i32>(0),
    )
    .unwrap_or(0) > 0;
```

### 迁移时机
- 每次解锁vault时
- 在`init_schema()`函数中调用`migrate_schema()`
- 先创建表，再迁移字段

## 未来版本

### 计划中的迁移
如果未来版本有更多数据库变更：
- v0.4.0: 可能添加多级分组支持
- v0.5.0: 可能添加密码历史记录
- v1.0.0: 可能重构整个schema

### 迁移框架
考虑引入版本号管理：
```sql
-- 在 metadata 表中存储版本
INSERT INTO metadata (key, value) VALUES ('schema_version', '3');

-- 根据版本号执行相应迁移
if current_version < 3 {
    migrate_to_v3(db)?;
}
```

## 总结

✅ **自动迁移已实现**
- 无需手动操作
- 安全可靠
- 向前兼容

⚠️ **注意事项**
- 首次使用前备份vault
- 不要回退到旧版本
- 定期备份很重要

---

**文档版本：** 1.0  
**适用版本：** v0.3.0+  
**最后更新：** 2026-06-12
