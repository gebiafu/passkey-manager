# Windows Hello 使用指南

## 🎯 功能概述

Windows Hello集成允许您使用生物识别（指纹、面部识别）或PIN码快速解锁密码库，无需每次输入主密码。

## 🔐 工作原理

1. **首次设置**：使用主密码解锁vault后，可选择启用Windows Hello
2. **密钥存储**：主密钥加密存储在Windows凭据管理器中
3. **快速解锁**：下次只需生物识别认证即可解锁，无需输入密码
4. **安全保护**：密钥受Windows系统级加密保护，只能通过生物识别访问

## 📋 系统要求

### 必需条件
- **操作系统**：Windows 10 1809+ 或 Windows 11
- **硬件**：支持Windows Hello的设备
  - 指纹识别器
  - 红外摄像头（面部识别）
  - 或已设置PIN码

### 检查方法
1. 打开**设置** > **账户** > **登录选项**
2. 查看是否有"Windows Hello 面部识别"、"Windows Hello 指纹"或"PIN"选项
3. 至少启用一种认证方式

## 🚀 快速开始

### 方法一：首次解锁后自动提示

1. 使用主密码解锁vault
2. 2秒后会自动弹出提示框：
   ```
   启用 Windows Hello？
   使用生物识别（指纹、面部识别）快速解锁密码库，无需每次输入密码。
   [启用] [稍后]
   ```
3. 点击**启用**
4. 完成生物识别认证
5. 看到"Windows Hello 已启用！"提示

### 方法二：手动启用

1. 解锁vault后，在主界面顶部找到**Windows Hello**按钮
2. 点击下拉菜单 > **启用 Windows Hello**
3. 完成生物识别认证
4. 启用成功

## 📖 详细使用流程

### 首次启用

```
步骤1: 使用密码解锁vault
  ↓
步骤2: 点击"Windows Hello"按钮 > "启用 Windows Hello"
  ↓
步骤3: 系统弹出生物识别提示（例如："将手指放在指纹识别器上"）
  ↓
步骤4: 完成识别后，密钥自动存储
  ↓
步骤5: 显示"Windows Hello 已启用！"
```

### 使用Windows Hello解锁

```
步骤1: 启动应用
  ↓
步骤2: 在解锁页面选择vault文件（或自动加载上次路径）
  ↓
步骤3: 勾选"使用 Windows Hello"复选框
  ↓
步骤4: 点击"Windows Hello 解锁"按钮
  ↓
步骤5: 完成生物识别认证
  ↓
步骤6: 自动解锁，进入主界面
```

### 禁用Windows Hello

```
步骤1: 在主界面点击"Windows Hello"按钮
  ↓
步骤2: 选择"禁用 Windows Hello"
  ↓
步骤3: 确认操作
  ↓
步骤4: 存储的密钥被删除
  ↓
步骤5: 下次需要使用密码解锁
```

## 🎨 UI功能说明

### 解锁页面

- **复选框**：`☐ 使用 Windows Hello`
  - 仅当Windows Hello可用时显示
  - 勾选后隐藏密码输入框
  
- **解锁按钮**：`🛡️ Windows Hello 解锁`
  - 勾选Windows Hello时显示
  - 点击触发生物识别认证

### 主界面

- **Windows Hello按钮**（顶部工具栏）
  - 仅当Windows Hello可用时显示
  - 下拉菜单：
    - ✅ **启用 Windows Hello** - 未启用时显示
    - ❌ **禁用 Windows Hello** - 已启用时显示（红色）

### 自动提示对话框

首次解锁后2秒自动弹出（仅提示一次）：

```
┌─────────────────────────────────┐
│  启用 Windows Hello？           │
├─────────────────────────────────┤
│  使用生物识别（指纹、面部识别） │
│  快速解锁密码库，无需每次输入   │
│  密码。                         │
│                                 │
│         [启用]    [稍后]        │
└─────────────────────────────────┘
```

点击**稍后**后不再提示（但可手动启用）。

## 🔒 安全说明

### 密钥存储

- **位置**：Windows凭据管理器（Credential Vault）
- **资源名**：`PasskeyManager`
- **用户名**：vault文件路径
- **密码**：base64编码的32字节AES密钥
- **保护**：Windows系统级加密，需要生物识别才能访问

### 安全保证

✅ **系统级保护**
- 密钥由Windows CNG（Cryptography Next Generation）加密
- 只能通过Windows Hello认证访问
- 无法通过编程方式绕过认证

✅ **多层防护**
- 主密钥仍然是vault的最终安全保障
- Windows Hello只是便捷访问方式
- 禁用后密钥立即删除

✅ **隔离性**
- 每个vault文件独立存储密钥
- 不同vault之间完全隔离
- 删除vault文件不影响其他密钥

### 风险提示

⚠️ **以下情况可能无法使用Windows Hello解锁**

1. **Windows用户账户更改**
   - 解决方法：使用密码解锁，重新启用Windows Hello

2. **生物识别设备故障**
   - 解决方法：使用PIN码或密码解锁

3. **Windows Hello被管理员禁用**
   - 解决方法：只能使用密码解锁

4. **系统重装或迁移**
   - 解决方法：密钥丢失，需使用密码解锁并重新启用

## ❓ 常见问题

### Q1: Windows Hello按钮不显示？

**可能原因：**
- Windows Hello未在系统中启用
- 设备不支持生物识别
- 应用无法检测到Windows Hello

**解决方法：**
1. 检查系统设置 > 账户 > 登录选项
2. 至少设置一种Windows Hello方式（指纹/面部/PIN）
3. 重启应用

### Q2: 生物识别认证失败？

**可能原因：**
- 识别器无法识别
- 超时
- 用户取消

**解决方法：**
1. 重试生物识别
2. 清洁指纹识别器或调整面部位置
3. 使用密码解锁

### Q3: 提示"未找到存储的密钥"？

**可能原因：**
- 未启用Windows Hello
- 密钥被手动删除
- 系统凭据管理器被清空

**解决方法：**
1. 使用密码解锁
2. 重新启用Windows Hello

### Q4: 如何迁移到新设备？

**步骤：**
1. 在新设备上安装应用
2. 复制vault文件（.pkey）到新设备
3. 使用主密码解锁
4. 重新启用Windows Hello

**注意**：Windows Hello密钥不可迁移，必须在新设备重新设置。

### Q5: 忘记主密码怎么办？

**重要提醒**：
- Windows Hello只是便捷访问方式
- 如果忘记主密码且Windows Hello失效，**无法恢复vault**
- 建议：
  1. 将主密码写在安全的地方
  2. 定期导出密码（功能待实现）
  3. 使用密码管理最佳实践

### Q6: 可以同时在多台电脑上使用吗？

**可以，但需要注意：**
- vault文件可以在多台电脑使用
- 每台电脑需要单独启用Windows Hello
- 密钥存储在各自的Windows凭据管理器中
- 修改vault后需要同步文件

## 🛠️ 高级功能

### 查看存储的密钥

使用Windows凭据管理器：

1. 按 `Win + R` 打开运行对话框
2. 输入 `control /name Microsoft.CredentialManager`
3. 点击**Windows 凭据**
4. 查找 `PasskeyManager` 相关条目

### 手动删除密钥

如果应用无法删除，手动操作：

1. 打开凭据管理器（同上）
2. 找到对应的 `PasskeyManager` 条目
3. 点击展开 > **删除**

### 多vault管理

每个vault文件对应一个独立密钥：

```
vault-personal.pkey  → PasskeyManager (C:\Users\...\vault-personal.pkey)
vault-work.pkey      → PasskeyManager (C:\Users\...\vault-work.pkey)
vault-family.pkey    → PasskeyManager (C:\Users\...\vault-family.pkey)
```

可以为不同vault分别启用/禁用Windows Hello。

## 📊 功能对比

| 功能 | 密码解锁 | Windows Hello解锁 |
|------|---------|-------------------|
| 安全性 | ⭐⭐⭐⭐⭐ | ⭐⭐⭐⭐⭐ |
| 便捷性 | ⭐⭐⭐ | ⭐⭐⭐⭐⭐ |
| 速度 | 慢 | 快（<2秒） |
| 跨设备 | ✅ | ❌（需重新设置） |
| 离线使用 | ✅ | ✅ |
| 键盘记录器防护 | ❌ | ✅ |
| 忘记密码恢复 | ❌ | ❌ |

## 🎯 最佳实践

### 推荐使用场景

✅ **适合使用Windows Hello：**
- 个人电脑，仅自己使用
- 需要频繁解锁vault
- 担心输入密码被窥视
- 使用公共场所（咖啡厅、图书馆）

❌ **不适合使用Windows Hello：**
- 共享电脑
- 高度敏感数据（建议每次输入密码）
- 需要在多台设备使用
- Windows Hello不可靠的设备

### 安全建议

1. **保留主密码**
   - 将主密码写在安全的地方
   - 不要完全依赖Windows Hello

2. **定期验证**
   - 每月至少用密码解锁一次
   - 确保没有忘记主密码

3. **备份vault文件**
   - 定期备份.pkey文件
   - 多个安全位置存储

4. **设备安全**
   - 启用Windows Hello需要先保证设备安全
   - 使用强Windows账户密码
   - 启用BitLocker加密

5. **禁用后清理**
   - 不再使用时及时禁用Windows Hello
   - 删除vault文件前先禁用

## 🔄 更新日志

### v0.2.0 (2026-06-12)
- ✨ 新增完整Windows Hello集成
- ✨ 自动提示启用功能
- ✨ 主界面Windows Hello管理按钮
- ✨ 密钥安全存储到Windows凭据管理器
- 🐛 修复解锁流程bug
- 🔒 提升安全性（系统级密钥保护）

## 📞 技术支持

### 报告问题

如果遇到问题，请提供以下信息：

1. Windows版本（运行 `winver` 查看）
2. 是否启用Windows Hello（设置中检查）
3. 错误消息截图
4. 操作步骤

### 开发信息

- **Windows API**: `Security.Credentials` 和 `Security.Credentials.UI`
- **加密方式**: AES-256-GCM + Argon2id
- **密钥长度**: 32字节（256位）
- **存储格式**: Base64编码

## 📚 相关资源

- [Windows Hello官方文档](https://docs.microsoft.com/windows/security/identity-protection/hello-for-business/)
- [Windows凭据管理器说明](https://support.microsoft.com/windows/accessing-credential-manager)
- [项目GitHub仓库](#) （待填写）

---

**最后更新：** 2026-06-12  
**版本：** 0.2.0  
**作者：** PassKey Manager Team
