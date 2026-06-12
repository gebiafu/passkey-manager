# 🔐 PassKey Manager

> **最新版本：v0.3.0** - 功能完整的本地密码管理器  
> 安全、便捷、现代化的密码管理解决方案

一个基于 Rust 和 Tauri 构建的安全本地密码管理器，具有现代化UI、强加密和Windows Hello集成。

## ✨ 主要特性

### 核心功能 ✅
- **🔒 强加密**：AES-256-GCM + Argon2id 密钥派生
- **📁 分组管理**：灵活的密码分组和组织
- **🔍 快速搜索**：全局密码搜索
- **✏️ 完整编辑**：编辑密码的所有字段
- **🗑️ 回收站**：软删除，30天自动清理
- **🎨 网站图标**：自动获取favicon

### Windows Hello 集成 ✅
- **👆 生物识别解锁**：指纹/面部识别
- **💾 安全存储**：Windows凭据管理器
- **⚡ 快速登录**：2秒内解锁
- **🔐 系统级保护**：Windows CNG加密

### 系统集成 ✅
- **📋 剪贴板保护**：可配置自动清空（10-300秒）
- **🔄 自动锁定**：可配置超时时间（1-60分钟）
- **⚙️ 完整设置**：主题、行为、安全配置
- **🚫 安全防护**：禁用右键菜单和F12

### 现代化UI ✅
- **🎴 卡片式布局**：美观的密码列表
- **🎯 图标系统**：网站图标/彩色首字母
- **💡 悬停效果**：交互式高亮
- **📱 响应式设计**：适配各种屏幕

## 🎯 新版本亮点 (v0.3.0)

### 🆕 新功能
1. **密码回收站** - 误删除可恢复，30天自动清理
2. **网站图标** - 一键获取favicon，提升识别度
3. **密码编辑** - 完整的编辑功能，包括图标
4. **分组管理** - 编辑/删除分组，右键菜单操作
5. **设置页面** - 通用、安全、关于三个标签页
6. **数据库迁移** - 自动兼容旧版vault文件

### 🐛 Bug修复
1. 密码一致性检验增强
2. 锁定逻辑修复（复制密码不再触发锁定）
3. 窗口关闭后才自动锁定（5分钟）

### 🔒 安全增强
1. 禁用右键菜单和F12
2. 可配置的剪贴板超时
3. 可配置的自动锁定时间

## 🛠️ 技术栈

- **后端**：Rust（加密、数据库、系统集成）
- **前端**：Vue 3 + TypeScript
- **UI框架**：Ant Design Vue
- **应用框架**：Tauri 2.0
- **数据库**：SQLite（加密）
- **加密**：AES-256-GCM + Argon2id

## 📦 系统要求

### 开发环境
1. **Rust** (latest stable): https://rustup.rs/
2. **Node.js** (v18+): https://nodejs.org/
3. **Windows 10/11** (Windows Hello需要)

### 运行环境
- **操作系统**：Windows 10/11
- **内存**：4GB RAM 最低，8GB推荐
- **磁盘空间**：~100MB
- **Windows Hello**：可选，需要生物识别设备

## 🚀 快速开始

### 安装依赖

```bash
# 克隆仓库
git clone https://github.com/yourusername/passkey-manager.git
cd passkey-manager

# 安装依赖
npm install
```

### 开发模式

```bash
# 启动开发服务器
npm run tauri dev
```

### 生产构建

```bash
# 构建应用
npm run tauri build

# 可执行文件位于：
# src-tauri/target/release/passkey-manager.exe
```

## 📖 使用指南

### 创建密码库

1. 启动应用
2. 选择"创建新库"标签
3. 点击"浏览"选择保存位置
4. 输入强主密码（12+字符）
5. 确认密码
6. 点击"创建密码库"

### 解锁密码库

**方式一：密码解锁**
1. 选择"解锁密码库"标签
2. 选择vault文件
3. 输入主密码
4. 点击"解锁密码库"

**方式二：Windows Hello解锁**（需先启用）
1. 选择vault文件
2. 勾选"使用 Windows Hello"
3. 点击"Windows Hello 解锁"
4. 完成生物识别认证

### 管理密码

**添加密码：**
```
点击"新建密码"
  ↓
填写标题、用户名、密码
  ↓
输入网址 → 点击"获取图标"
  ↓
选择分组 → 保存
```

**编辑密码：**
```
找到密码 → 点击"编辑"
  ↓
修改任意字段
  ↓
重新获取图标（如需要）
  ↓
保存
```

**删除和恢复：**
```
点击"删除" → 移至回收站
  ↓
打开"回收站"菜单
  ↓
选择："恢复" 或 "永久删除"
```

### 启用Windows Hello

**首次启用：**
1. 解锁vault后等待2秒
2. 弹出提示："启用 Windows Hello？"
3. 点击"启用"
4. 完成生物识别认证

**或在设置中启用：**
1. 点击顶部"设置"按钮
2. 选择"安全"标签
3. 点击"启用 Windows Hello"
4. 完成认证

## 🔒 安全性

### 加密细节

- **算法**：AES-256-GCM（认证加密）
- **密钥派生**：Argon2id（64MB内存，3次迭代）
- **盐值**：每个vault 16字节随机
- **Nonce**：每次加密 12字节随机
- **完整性**：GCM认证标签防篡改

### 文件格式

```
[256字节头部]
  - Magic: "PKEY" (4 bytes)
  - Version: 1 (2 bytes)
  - Argon2 Salt: (16 bytes)
  - AES Nonce: (12 bytes)
  - Reserved: (222 bytes)
[加密载荷]
  - SQLite数据库 (AES-256-GCM加密)
```

### 安全最佳实践

1. ✅ **强主密码**：20+字符，包含大小写、数字、符号
2. ✅ **定期备份**：vault文件备份到安全位置
3. ✅ **启用Windows Hello**：便捷且安全
4. ✅ **系统安全**：启用BitLocker、使用杀毒软件
5. ⚠️ **记住主密码**：无法恢复，务必牢记

### 安全限制

⚠️ **本工具无法防护：**
- 系统级恶意软件（键盘记录器、屏幕录制）
- 已解锁状态下的物理访问
- 弱主密码的暴力破解

## 📊 功能对比

| 功能 | v0.1.0 | v0.2.0 | v0.3.0 |
|------|--------|--------|--------|
| 密码CRUD | ✅ | ✅ | ✅ |
| 分组管理 | ✅ | ✅ | ✅ 增强 |
| 搜索 | ✅ | ✅ | ✅ |
| Windows Hello | ❌ | ✅ | ✅ 增强 |
| 密码编辑 | ❌ | ❌ | ✅ |
| 回收站 | ❌ | ❌ | ✅ |
| 网站图标 | ❌ | ❌ | ✅ |
| 设置页面 | ❌ | ❌ | ✅ |
| 剪贴板保护 | ❌ | ✅ | ✅ 可配置 |
| 自动锁定 | ❌ | ✅ | ✅ 优化 |

## 🗺️ 开发路线图

### ✅ Phase 1: 核心基础 (已完成)
- [x] 加密vault创建和解锁
- [x] 密码CRUD操作
- [x] 分组管理
- [x] 搜索功能
- [x] 现代UI

### ✅ Phase 2: 增强功能 (已完成)
- [x] 密码生成器
- [x] 密码强度指示
- [x] 更新/删除操作
- [x] 详情模态框

### ✅ Phase 3: 系统集成 (已完成)
- [x] Windows Hello集成
- [x] 剪贴板自动清空
- [x] 系统托盘图标
- [x] 全局快捷键
- [x] 自动锁定

### 🆕 Phase 3.5: 重大更新 (v0.3.0)
- [x] 密码回收站
- [x] 网站图标
- [x] 密码编辑
- [x] 分组管理增强
- [x] 设置页面
- [x] 数据库迁移

### 🔜 Phase 4: 高级功能 (v0.4.0 计划中)
- [ ] 多级分组（嵌套分组）
- [ ] 密码历史记录
- [ ] 密码过期提醒
- [ ] 导入/导出（CSV, JSON）
- [ ] 自定义图标上传
- [ ] 主题切换实现

### 🔮 Phase 5: 发布准备 (v1.0.0 计划中)
- [ ] 动画和过渡效果
- [ ] 性能优化（虚拟滚动）
- [ ] 代码签名
- [ ] 自动更新器
- [ ] 完整文档
- [ ] 视频教程

## 🏗️ 项目结构

```
passkey-manager/
├── src/                          # 前端 (Vue)
│   ├── components/
│   │   ├── MainPage.vue          # 主界面 (627行)
│   │   ├── UnlockPage.vue        # 解锁页面
│   │   └── SettingsModal.vue     # 设置页面 (290行)
│   ├── utils/
│   │   └── api.ts                # API接口
│   └── stores/
│       └── auth.ts               # 状态管理
├── src-tauri/                    # 后端 (Rust)
│   └── src/
│       ├── crypto/               # 加密模块
│       ├── database/             # 数据库
│       │   ├── schema.rs         # Schema + 迁移
│       │   └── query.rs          # 查询函数
│       ├── auth/                 # Windows Hello
│       ├── system/               # 系统集成
│       ├── commands.rs           # Tauri命令
│       └── state.rs              # 应用状态
├── docs/                         # 文档
│   ├── UPGRADE_v0.3.0_SUMMARY.md
│   ├── DATABASE_MIGRATION.md
│   ├── WINDOWS_HELLO_GUIDE.md
│   ├── QUICK_START.md
│   └── RELEASE_NOTES_v0.3.0.md
└── README.md                     # 本文件
```

## 📚 文档

- **[快速启动](QUICK_START.md)** - 立即开始使用
- **[升级指南](UPGRADE_v0.3.0_SUMMARY.md)** - v0.3.0详细说明
- **[Windows Hello指南](WINDOWS_HELLO_GUIDE.md)** - 生物识别详解
- **[数据库迁移](DATABASE_MIGRATION.md)** - 版本兼容性
- **[发布说明](RELEASE_NOTES_v0.3.0.md)** - 版本变更

## 🧪 测试

### 运行测试

```bash
# 后端测试
cd src-tauri
cargo test

# 前端测试
npm run test
```

### 测试覆盖

- ✅ 加密/解密功能
- ✅ 数据库操作
- ✅ API命令
- ✅ UI组件
- ⏳ 集成测试（计划中）

## 🤝 贡献

欢迎贡献！请遵循以下步骤：

1. Fork项目
2. 创建功能分支 (`git checkout -b feature/AmazingFeature`)
3. 提交更改 (`git commit -m 'Add some AmazingFeature'`)
4. 推送到分支 (`git push origin feature/AmazingFeature`)
5. 开启Pull Request

### 开发规范

- 代码风格：遵循Rust和TypeScript标准
- 提交信息：使用Conventional Commits
- 文档：更新相关文档
- 测试：添加必要的测试

## 📝 版本历史

- **v0.3.0** (2026-06-12) - 重大功能更新
  - 新增回收站、编辑、图标等功能
  - UI全面优化
  - Bug修复和安全增强

- **v0.2.0** (2026-05-15) - Windows Hello集成
  - 生物识别解锁
  - 系统托盘
  - 剪贴板保护

- **v0.1.0** (2026-03-20) - 初始版本
  - 基础密码管理
  - AES-256加密
  - 分组功能

## 📄 许可证

MIT License

Copyright (c) 2026 PassKey Manager

查看 [LICENSE](LICENSE) 文件了解详情。

## ⚠️ 免责声明

本软件按"原样"提供，不提供任何保证。请始终备份您的vault文件。作者不对数据丢失或安全漏洞负责。

## 🙏 致谢

- [Tauri](https://tauri.app/) - 跨平台应用框架
- [Vue.js](https://vuejs.org/) - 前端框架
- [Ant Design Vue](https://antdv.com/) - UI组件
- [RustCrypto](https://github.com/RustCrypto) - 加密库
- 所有贡献者和测试用户

## 📞 支持

- **问题反馈**：[GitHub Issues](https://github.com/yourusername/passkey-manager/issues)
- **功能建议**：[GitHub Discussions](https://github.com/yourusername/passkey-manager/discussions)
- **邮件支持**：support@example.com

---

<div align="center">

**当前状态**：🎉 v0.3.0 生产就绪

**星标支持** ⭐ | **Fork使用** 🍴 | **反馈建议** 💬

Made with ❤️ by PassKey Manager Team

</div>
