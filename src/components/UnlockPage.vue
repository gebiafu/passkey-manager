<template>
  <div class="unlock-container">
    <div class="unlock-card">
      <div class="logo-section">
        <div class="logo-icon">
          <LockOutlined />
        </div>
        <h1 class="app-title">PassKey</h1>
        <p class="app-subtitle">安全的密码管理工具</p>
      </div>

      <a-tabs v-model:activeKey="mode" centered>
        <a-tab-pane key="unlock" tab="解锁密码库" />
        <a-tab-pane key="create" tab="创建新库" />
      </a-tabs>

      <a-form :model="form" layout="vertical" @submit.prevent="handleSubmit">
        <a-form-item label="密码库位置">
          <a-input-group compact>
            <a-input v-model:value="form.path" :placeholder="mode === 'create' ? '选择保存位置' : '选择密码库文件'" style="width: calc(100% - 80px)" />
            <a-button @click="selectFile">
              <template #icon><FolderOpenOutlined /></template>
              浏览
            </a-button>
          </a-input-group>
        </a-form-item>

        <a-form-item v-if="mode === 'unlock' && windowsHelloAvailable">
          <a-checkbox v-model:checked="useWindowsHello">
            <SafetyOutlined /> 使用 Windows Hello
          </a-checkbox>
        </a-form-item>

        <template v-if="!useWindowsHello">
          <a-form-item label="主密码">
            <a-input-password v-model:value="form.password" placeholder="请输入主密码" />
          </a-form-item>

          <a-form-item v-if="mode === 'create'" label="确认密码">
            <a-input-password v-model:value="form.confirmPassword" placeholder="请再次输入主密码" />
          </a-form-item>
        </template>

        <a-alert v-if="error" :message="error" type="error" show-icon style="margin-bottom: 16px" />

        <a-button v-if="useWindowsHello && mode === 'unlock'" type="primary" block size="large" :loading="loading" @click="handleWindowsHelloAuth">
          <template #icon><SafetyOutlined /></template>
          Windows Hello 解锁
        </a-button>
        <a-button v-else type="primary" block size="large" html-type="submit" :loading="loading">
          {{ mode === 'create' ? '创建密码库' : '解锁密码库' }}
        </a-button>
      </a-form>

      <a-alert v-if="mode === 'create'" message="密码库使用 AES-256-GCM 加密，请务必记住主密码" type="info" style="margin-top: 16px" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, watch } from 'vue';
import { message } from 'ant-design-vue';
import { LockOutlined, FolderOpenOutlined, SafetyOutlined } from '@ant-design/icons-vue';
import { open as openDialog, save as saveDialog } from '@tauri-apps/plugin-dialog';
import { createVault, unlockVault, isWindowsHelloAvailable, authenticateWindowsHello, unlockVaultWithWindowsHello } from '../utils/api';
import { useAuthStore } from '../stores/auth';

const authStore = useAuthStore();
const mode = ref<'unlock' | 'create'>('unlock');
const form = ref({ path: '', password: '', confirmPassword: '' });
const error = ref('');
const loading = ref(false);
const useWindowsHello = ref(false);
const windowsHelloAvailable = ref(false);
const hasStoredKey = ref(false);

onMounted(async () => {
  try {
    windowsHelloAvailable.value = await isWindowsHelloAvailable();
    // 尝试从 localStorage 加载上次的路径
    const lastPath = localStorage.getItem('lastVaultPath');
    if (lastPath) {
      form.value.path = lastPath;
    }
  } catch (e) {
    console.error('检查 Windows Hello 失败:', e);
    windowsHelloAvailable.value = false;
  }
});

watch(mode, (newMode) => {
  if (newMode === 'create') {
    useWindowsHello.value = false;
  }
  error.value = '';
});

watch(() => form.value.path, async (newPath) => {
  if (newPath && mode.value === 'unlock' && windowsHelloAvailable.value) {
    // 检查是否有存储的密钥（通过尝试解锁来判断）
    hasStoredKey.value = false;
    useWindowsHello.value = false;
  }
});

async function selectFile() {
  try {
    if (mode.value === 'create') {
      const selected = await saveDialog({
        filters: [{ name: '密码库文件', extensions: ['pkey'] }],
        defaultPath: 'my-passwords.pkey',
        title: '保存密码库'
      });
      if (selected) form.value.path = selected;
    } else {
      const selected = await openDialog({
        filters: [{ name: '密码库文件', extensions: ['pkey'] }],
        multiple: false,
        directory: false,
        title: '选择密码库文件'
      });
      if (selected) {
        form.value.path = Array.isArray(selected) ? selected[0] : selected;
      }
    }
  } catch (e: any) {
    console.error('文件选择错误:', e);
    message.error('文件选择失败，请手动输入路径');
  }
}

async function handleWindowsHelloAuth() {
  if (!form.value.path) {
    error.value = '请选择密码库文件';
    return;
  }
  loading.value = true;
  error.value = '';
  try {
    // 首先进行生物识别认证
    const authenticated = await authenticateWindowsHello();
    if (!authenticated) {
      error.value = 'Windows Hello 认证失败或被取消';
      loading.value = false;
      return;
    }

    // 认证成功后，使用存储的密钥解锁
    await unlockVaultWithWindowsHello(form.value.path);

    // 保存路径到 store 和 localStorage
    authStore.setVaultPath(form.value.path);
    localStorage.setItem('lastVaultPath', form.value.path);

    message.success('解锁成功！');
    window.location.reload();
  } catch (e: any) {
    console.error('Windows Hello 解锁错误:', e);
    error.value = e.toString().includes('No stored key')
      ? '未找到存储的密钥，请先使用密码解锁并启用 Windows Hello'
      : '解锁失败：' + (e.message || e.toString());
  } finally {
    loading.value = false;
  }
}

async function handleSubmit() {
  error.value = '';
  if (!form.value.path || !form.value.password) {
    error.value = '请填写所有字段';
    return;
  }
  if (mode.value === 'create') {
    if (!form.value.confirmPassword) {
      error.value = '请确认密码';
      return;
    }
    if (form.value.password !== form.value.confirmPassword) {
      error.value = '两次输入的密码不一致';
      return;
    }
  }

  loading.value = true;
  try {
    if (mode.value === 'create') {
      await createVault(form.value.path, form.value.password);
      message.success('密码库创建成功！');
    } else {
      await unlockVault(form.value.path, form.value.password);
      message.success('解锁成功！');
    }

    // 保存路径到 store 和 localStorage
    authStore.setVaultPath(form.value.path);
    localStorage.setItem('lastVaultPath', form.value.path);

    window.location.reload();
  } catch (e: any) {
    console.error('操作失败:', e);
    error.value = '错误：' + (e.message || e.toString());
  } finally {
    loading.value = false;
  }
}
</script>

<style scoped>
.unlock-container {
  min-height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  padding: 20px;
}

.unlock-card {
  width: 100%;
  max-width: 450px;
  background: white;
  border-radius: 8px;
  padding: 32px;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.15);
}

.logo-section {
  text-align: center;
  margin-bottom: 32px;
}

.logo-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 64px;
  height: 64px;
  background: #1890ff;
  border-radius: 12px;
  margin-bottom: 16px;
  font-size: 32px;
  color: white;
}

.app-title {
  font-size: 28px;
  font-weight: 600;
  color: #1a1a1a;
  margin-bottom: 8px;
}

.app-subtitle {
  color: #8c8c8c;
  font-size: 14px;
}
</style>
