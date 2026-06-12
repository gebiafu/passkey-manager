<template>
  <a-modal
    v-model:open="visible"
    title="设置"
    :footer="null"
    width="600px"
    @cancel="handleClose"
  >
    <a-tabs v-model:activeKey="activeTab">
      <a-tab-pane key="general" tab="通用">
        <a-form layout="vertical">
          <a-form-item label="主题">
            <a-radio-group v-model:value="settings.theme">
              <a-radio value="light">浅色</a-radio>
              <a-radio value="dark">深色</a-radio>
              <a-radio value="auto">跟随系统</a-radio>
            </a-radio-group>
          </a-form-item>

          <a-form-item label="点击关闭按钮时">
            <a-radio-group v-model:value="settings.closeAction">
              <a-radio value="minimize">最小化到托盘</a-radio>
              <a-radio value="exit">退出程序</a-radio>
            </a-radio-group>
          </a-form-item>

          <a-form-item label="最小化后自动锁定">
            <a-switch v-model:checked="settings.lockOnMinimize" />
            <div class="setting-description">最小化到托盘后自动锁定密码库</div>
          </a-form-item>

          <a-form-item label="自动锁定时间（分钟）">
            <a-input-number
              v-model:value="settings.autoLockMinutes"
              :min="1"
              :max="60"
              style="width: 150px"
            />
            <div class="setting-description">窗口关闭或最小化后自动锁定的时间</div>
          </a-form-item>

          <a-form-item label="剪贴板自动清空（秒）">
            <a-input-number
              v-model:value="settings.clipboardTimeout"
              :min="10"
              :max="300"
              style="width: 150px"
            />
            <div class="setting-description">复制密码后自动清空剪贴板的时间</div>
          </a-form-item>
        </a-form>
      </a-tab-pane>

      <a-tab-pane key="security" tab="安全">
        <a-form layout="vertical">
          <a-form-item label="Windows Hello">
            <div class="windows-hello-status">
              <span :class="['status-indicator', windowsHelloEnabled ? 'enabled' : 'disabled']"></span>
              <span>{{ windowsHelloEnabled ? '已启用' : '未启用' }}</span>
            </div>
            <a-button
              v-if="!windowsHelloEnabled && windowsHelloAvailable"
              type="primary"
              @click="handleEnableWindowsHello"
              style="margin-top: 8px"
            >
              启用 Windows Hello
            </a-button>
            <a-button
              v-if="windowsHelloEnabled"
              danger
              @click="handleDisableWindowsHello"
              style="margin-top: 8px"
            >
              禁用 Windows Hello
            </a-button>
          </a-form-item>

          <a-form-item label="回收站清理">
            <a-button @click="handleCleanupTrash">
              <DeleteOutlined /> 清空回收站（30天以上）
            </a-button>
            <div class="setting-description">自动删除回收站中超过30天的密码</div>
          </a-form-item>
        </a-form>
      </a-tab-pane>

      <a-tab-pane key="about" tab="关于">
        <div class="about-section">
          <div class="about-logo">
            <LockOutlined style="font-size: 48px; color: #1890ff;" />
          </div>
          <h2>PassKey Manager</h2>
          <p class="version">版本 0.3.0</p>
          <a-divider />
          <div class="about-info">
            <p><strong>描述：</strong>安全的本地密码管理器</p>
            <p><strong>加密：</strong>AES-256-GCM + Argon2id</p>
            <p><strong>开源协议：</strong>MIT License</p>
          </div>
          <a-divider />
          <div class="about-actions">
            <a-button type="link" @click="openGithub">
              <GithubOutlined /> GitHub
            </a-button>
            <a-button type="link" @click="openDocs">
              <FileTextOutlined /> 文档
            </a-button>
          </div>
        </div>
      </a-tab-pane>
    </a-tabs>

    <div class="settings-footer">
      <a-space>
        <a-button @click="handleReset">重置</a-button>
        <a-button type="primary" @click="handleSave">保存</a-button>
      </a-space>
    </div>
  </a-modal>
</template>

<script setup lang="ts">
import { ref, reactive, watch, onMounted } from 'vue';
import { message, Modal } from 'ant-design-vue';
import { LockOutlined, DeleteOutlined, GithubOutlined, FileTextOutlined } from '@ant-design/icons-vue';
import { isWindowsHelloAvailable, authenticateWindowsHello, storeWindowsHelloKey, removeWindowsHelloKey, cleanupTrash } from '../utils/api';
import { useAuthStore } from '../stores/auth';

const props = defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  (e: 'update:open', value: boolean): void;
  (e: 'settingsChanged', settings: any): void;
}>();

const authStore = useAuthStore();
const visible = ref(props.open);
const activeTab = ref('general');
const windowsHelloAvailable = ref(false);
const windowsHelloEnabled = ref(false);

const settings = reactive({
  theme: 'light',
  closeAction: 'minimize',
  lockOnMinimize: false,
  autoLockMinutes: 5,
  clipboardTimeout: 30,
});

watch(() => props.open, (val) => {
  visible.value = val;
  if (val) {
    loadSettings();
    checkWindowsHello();
  }
});

watch(visible, (val) => {
  emit('update:open', val);
});

onMounted(() => {
  loadSettings();
  checkWindowsHello();
});

function loadSettings() {
  const saved = localStorage.getItem('appSettings');
  if (saved) {
    Object.assign(settings, JSON.parse(saved));
  }
  windowsHelloEnabled.value = localStorage.getItem('windowsHelloEnabled') === 'true';
}

async function checkWindowsHello() {
  try {
    windowsHelloAvailable.value = await isWindowsHelloAvailable();
  } catch (e) {
    windowsHelloAvailable.value = false;
  }
}

async function handleEnableWindowsHello() {
  try {
    const authenticated = await authenticateWindowsHello();
    if (!authenticated) {
      message.error('Windows Hello 认证失败');
      return;
    }

    const vaultPath = authStore.vaultPath || localStorage.getItem('lastVaultPath') || '';
    if (!vaultPath) {
      message.error('无法获取密码库路径');
      return;
    }

    await storeWindowsHelloKey(vaultPath);
    windowsHelloEnabled.value = true;
    localStorage.setItem('windowsHelloEnabled', 'true');
    message.success('Windows Hello 已启用');
  } catch (e: any) {
    message.error('启用失败：' + (e.message || e.toString()));
  }
}

async function handleDisableWindowsHello() {
  Modal.confirm({
    title: '确认禁用 Windows Hello？',
    content: '禁用后将删除存储的密钥，下次需要输入密码解锁。',
    okText: '确认',
    okType: 'danger',
    cancelText: '取消',
    onOk: async () => {
      try {
        const vaultPath = authStore.vaultPath || localStorage.getItem('lastVaultPath') || '';
        if (vaultPath) {
          await removeWindowsHelloKey(vaultPath);
        }
        windowsHelloEnabled.value = false;
        localStorage.removeItem('windowsHelloEnabled');
        message.success('Windows Hello 已禁用');
      } catch (e: any) {
        message.error('禁用失败：' + (e.message || e.toString()));
      }
    }
  });
}

async function handleCleanupTrash() {
  Modal.confirm({
    title: '确认清空回收站？',
    content: '将永久删除回收站中超过30天的所有密码，此操作无法撤销。',
    okText: '确认',
    okType: 'danger',
    cancelText: '取消',
    onOk: async () => {
      try {
        const count = await cleanupTrash();
        message.success(`已清理 ${count} 个过期密码`);
      } catch (e: any) {
        message.error('清理失败：' + (e.message || e.toString()));
      }
    }
  });
}

function handleSave() {
  localStorage.setItem('appSettings', JSON.stringify(settings));
  message.success('设置已保存');
  emit('settingsChanged', settings);
  handleClose();
}

function handleReset() {
  Modal.confirm({
    title: '确认重置设置？',
    content: '将恢复所有设置为默认值。',
    okText: '确认',
    cancelText: '取消',
    onOk: () => {
      settings.theme = 'light';
      settings.closeAction = 'minimize';
      settings.lockOnMinimize = false;
      settings.autoLockMinutes = 5;
      settings.clipboardTimeout = 30;
      message.success('设置已重置');
    }
  });
}

function handleClose() {
  visible.value = false;
}

function openGithub() {
  window.open('https://github.com/yourusername/passkey-manager', '_blank');
}

function openDocs() {
  window.open('https://github.com/yourusername/passkey-manager/wiki', '_blank');
}
</script>

<style scoped>
.setting-description {
  font-size: 12px;
  color: #8c8c8c;
  margin-top: 4px;
}

.windows-hello-status {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 8px;
}

.status-indicator {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  display: inline-block;
}

.status-indicator.enabled {
  background-color: #52c41a;
}

.status-indicator.disabled {
  background-color: #d9d9d9;
}

.about-section {
  text-align: center;
  padding: 20px;
}

.about-logo {
  margin-bottom: 16px;
}

.version {
  color: #8c8c8c;
  margin-bottom: 24px;
}

.about-info {
  text-align: left;
  padding: 0 20px;
}

.about-info p {
  margin-bottom: 8px;
}

.about-actions {
  display: flex;
  justify-content: center;
  gap: 16px;
}

.settings-footer {
  margin-top: 24px;
  text-align: right;
  border-top: 1px solid #f0f0f0;
  padding-top: 16px;
}
</style>
