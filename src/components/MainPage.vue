<template>
  <a-layout class="main-layout">
    <!-- 左侧边栏 -->
    <a-layout-sider width="250" theme="light" class="sider">
      <div class="logo-header">
        <LockOutlined class="logo-icon" />
        <span class="logo-text">PassKey</span>
      </div>

      <a-menu mode="inline" :selected-keys="[selectedKey]" @click="handleMenuClick">
        <a-menu-item key="all">
          <AppstoreOutlined />
          所有密码
        </a-menu-item>
        <a-menu-divider />
        <a-sub-menu key="groups" title="分组">
          <template #icon><FolderOutlined /></template>
          <a-menu-item v-for="group in groups" :key="'group-' + group.id" class="group-menu-item">
            <template #icon><span style="width: 0"></span></template>
            <span class="group-name">{{ group.name }}</span>
            <span class="group-actions">
              <EditOutlined class="group-action-icon" @click.stop="handleEditGroup(group)" />
              <DeleteOutlined class="group-action-icon delete-icon" @click.stop="handleDeleteGroup(group)" />
            </span>
          </a-menu-item>
          <a-menu-item key="add-group" @click="showGroupModal = true">
            <PlusOutlined /> 新建分组
          </a-menu-item>
        </a-sub-menu>
        <a-menu-divider />
        <a-menu-item key="trash">
          <DeleteOutlined />
          回收站
        </a-menu-item>
      </a-menu>
    </a-layout-sider>

    <!-- 主内容区 -->
    <a-layout>
      <a-layout-header class="header">
        <a-input-search
          v-model:value="searchQuery"
          placeholder="搜索密码..."
          style="max-width: 400px"
          @search="handleSearch"
        />
        <div class="header-actions">
          <a-button v-if="selectedKey !== 'trash'" type="primary" @click="showEntryModal = true">
            <PlusOutlined /> 新建密码
          </a-button>
          <a-button @click="showSettings = true">
            <SettingOutlined /> 设置
          </a-button>
          <a-button @click="handleLock">
            <LogoutOutlined /> 锁定
          </a-button>
        </div>
      </a-layout-header>

      <a-layout-content class="content">
        <!-- 正常密码列表 -->
        <div v-if="selectedKey !== 'trash'" class="password-list-container">
          <a-list :data-source="entries" :loading="loading" class="password-list">
            <template #renderItem="{ item, index }">
              <a-list-item
                class="password-item"
                :class="{ 'selected-item': selectedEntryIndex === index }"
                @click="selectedEntryIndex = index"
              >
                <a-list-item-meta>
                  <template #avatar>
                    <a-avatar v-if="item.icon" :src="item.icon" />
                    <a-avatar v-else :style="{ backgroundColor: getColorFromText(item.title) }">
                      {{ item.title[0].toUpperCase() }}
                    </a-avatar>
                  </template>
                  <template #title>
                    <div class="password-title-row">
                      <span class="password-title">{{ item.title }}</span>
                      <span v-if="item.url" class="password-url">{{ item.url }}</span>
                    </div>
                  </template>
                  <template #description>
                    <span class="password-username">{{ item.username || '无用户名' }}</span>
                  </template>
                </a-list-item-meta>
                <div class="password-actions">
                  <a-tooltip title="编辑">
                    <a-button type="text" size="small" class="action-btn" @click.stop="handleEdit(item)">
                      <EditOutlined />
                    </a-button>
                  </a-tooltip>
                  <a-tooltip title="复制密码">
                    <a-button type="text" size="small" class="action-btn" @click.stop="copyPassword(item.password)">
                      <CopyOutlined />
                    </a-button>
                  </a-tooltip>
                  <a-tooltip title="删除">
                    <a-button type="text" size="small" class="action-btn action-btn-danger" @click.stop="handleDelete(item.id)">
                      <DeleteOutlined />
                    </a-button>
                  </a-tooltip>
                </div>
              </a-list-item>
            </template>
          </a-list>
        </div>

        <!-- 回收站列表 -->
        <div v-else class="password-list-container">
          <a-list :data-source="trashEntries" :loading="loading" class="password-list">
            <template #renderItem="{ item }">
              <a-list-item class="password-item trash-item">
                <a-list-item-meta>
                  <template #avatar>
                    <a-avatar :style="{ backgroundColor: '#d9d9d9' }">
                      <DeleteOutlined />
                    </a-avatar>
                  </template>
                  <template #title>
                    <span class="password-title">{{ item.title }}</span>
                  </template>
                  <template #description>
                    <span class="password-username">
                      删除于：{{ formatDate(item.deleted_at) }}
                    </span>
                  </template>
                </a-list-item-meta>
                <div class="password-actions">
                  <a-tooltip title="恢复">
                    <a-button type="text" size="small" class="action-btn" @click.stop="handleRestore(item.id)">
                      <RollbackOutlined />
                    </a-button>
                  </a-tooltip>
                  <a-tooltip title="永久删除">
                    <a-button type="text" size="small" class="action-btn action-btn-danger" @click.stop="handlePermanentDelete(item.id)">
                      <DeleteOutlined />
                    </a-button>
                  </a-tooltip>
                </div>
              </a-list-item>
            </template>
          </a-list>
        </div>
      </a-layout-content>
    </a-layout>

    <!-- 新建/编辑分组对话框 -->
    <a-modal
      v-model:open="showGroupModal"
      :title="editingGroup ? '编辑分组' : '新建分组'"
      @ok="handleSaveGroup"
    >
      <a-form-item label="分组名称">
        <a-input v-model:value="groupForm.name" placeholder="请输入分组名称" />
      </a-form-item>
    </a-modal>

    <!-- 新建/编辑密码对话框 -->
    <a-modal
      v-model:open="showEntryModal"
      :title="editingEntry ? '编辑密码' : '新建密码'"
      @ok="handleSaveEntry"
      :width="600"
    >
      <a-form :model="entryForm" layout="vertical">
        <a-form-item label="标题">
          <a-input v-model:value="entryForm.title" placeholder="例如：GitHub" />
        </a-form-item>
        <a-row :gutter="16">
          <a-col :span="12">
            <a-form-item label="用户名">
              <a-input v-model:value="entryForm.username" placeholder="用户名或邮箱" />
            </a-form-item>
          </a-col>
          <a-col :span="12">
            <a-form-item label="密码">
              <a-input-password v-model:value="entryForm.password" />
            </a-form-item>
          </a-col>
        </a-row>
        <a-form-item label="网址">
          <a-space style="width: 100%; display: flex;">
            <a-input v-model:value="entryForm.url" placeholder="https://example.com" style="flex: 1" />
            <a-button @click="handleFetchIcon" :loading="fetchingIcon">
              <CloudDownloadOutlined /> 获取图标
            </a-button>
          </a-space>
        </a-form-item>
        <a-form-item label="图标" v-if="entryForm.icon">
          <a-avatar :src="entryForm.icon" :size="48" />
        </a-form-item>
        <a-form-item label="备注">
          <a-textarea v-model:value="entryForm.notes" :rows="3" />
        </a-form-item>
        <a-form-item label="分组">
          <a-select v-model:value="entryForm.group_id" placeholder="选择分组">
            <a-select-option v-for="group in groups" :key="group.id" :value="group.id">
              {{ group.name }}
            </a-select-option>
          </a-select>
        </a-form-item>
      </a-form>
    </a-modal>

    <!-- 设置对话框 -->
    <SettingsModal v-model:open="showSettings" @settings-changed="handleSettingsChanged" />
  </a-layout>
</template>

<script setup lang="ts">
import { ref, onMounted, computed, onBeforeUnmount } from 'vue';
import { message, Modal } from 'ant-design-vue';
import {
  LockOutlined, FolderOutlined, PlusOutlined, LogoutOutlined, AppstoreOutlined,
  EditOutlined, CopyOutlined, DeleteOutlined, SettingOutlined, EllipsisOutlined,
  CloudDownloadOutlined, RollbackOutlined
} from '@ant-design/icons-vue';
import {
  listGroups, createGroup, updateGroup, deleteGroup,
  listEntries, createEntry, updateEntry, deleteEntry,
  searchEntries, lockVault, saveVault, copyPasswordWithTimeout,
  listTrash, restoreEntry, permanentDeleteEntry, fetchWebsiteIcon
} from '../utils/api';
import SettingsModal from './SettingsModal.vue';

const groups = ref<any[]>([]);
const entries = ref<any[]>([]);
const trashEntries = ref<any[]>([]);
const selectedKey = ref('all');
const selectedGroupId = ref('');
const loading = ref(false);
const searchQuery = ref('');
const showGroupModal = ref(false);
const showEntryModal = ref(false);
const showSettings = ref(false);
const editingGroup = ref<any>(null);
const editingEntry = ref<any>(null);
const fetchingIcon = ref(false);
const selectedEntryIndex = ref(-1);

const groupForm = ref({ name: '' });
const entryForm = ref({
  title: '',
  username: '',
  password: '',
  url: '',
  notes: '',
  icon: '',
  group_id: '',
});

// 键盘快捷键处理
const handleKeyDown = (e: KeyboardEvent) => {
  // 仅在主列表视图且有选中的密码时响应快捷键
  if (selectedKey.value !== 'trash' && selectedEntryIndex.value >= 0) {
    const entry = entries.value[selectedEntryIndex.value];
    if (!entry) return;

    // Ctrl+C 复制密码
    if (e.ctrlKey && e.key === 'c' && !e.shiftKey) {
      e.preventDefault();
      copyPassword(entry.password);
    }
    // Ctrl+B 复制账号
    else if (e.ctrlKey && e.key === 'b') {
      e.preventDefault();
      copyUsername(entry.username);
    }
  }
};

onMounted(async () => {
  await loadGroups();
  await loadAllEntries();
  window.addEventListener('keydown', handleKeyDown);
});

onBeforeUnmount(() => {
  window.removeEventListener('keydown', handleKeyDown);
});

async function loadGroups() {
  try {
    groups.value = await listGroups();
    if (groups.value.length > 0 && !entryForm.value.group_id) {
      entryForm.value.group_id = groups.value[0].id;
    }
  } catch (e: any) {
    message.error('加载分组失败：' + e);
  }
}

async function loadAllEntries() {
  if (selectedKey.value === 'trash') {
    await loadTrash();
    return;
  }

  loading.value = true;
  try {
    if (selectedKey.value === 'all') {
      // 加载所有分组的密码
      const allEntries: any[] = [];
      for (const group of groups.value) {
        const groupEntries = await listEntries(group.id);
        allEntries.push(...groupEntries);
      }
      entries.value = allEntries;
    } else if (selectedGroupId.value) {
      entries.value = await listEntries(selectedGroupId.value);
    }
  } catch (e: any) {
    message.error('加载密码失败：' + e);
  } finally {
    loading.value = false;
  }
}

async function loadTrash() {
  loading.value = true;
  try {
    trashEntries.value = await listTrash();
  } catch (e: any) {
    message.error('加载回收站失败：' + e);
  } finally {
    loading.value = false;
  }
}

function handleMenuClick({ key }: any) {
  selectedKey.value = key;
  if (key === 'all') {
    selectedGroupId.value = '';
    loadAllEntries();
  } else if (key === 'trash') {
    loadTrash();
  } else if (key.startsWith('group-')) {
    selectedGroupId.value = key.replace('group-', '');
    loadAllEntries();
  }
}

async function handleSearch() {
  if (!searchQuery.value) {
    await loadAllEntries();
    return;
  }
  loading.value = true;
  try {
    entries.value = await searchEntries(searchQuery.value);
  } catch (e: any) {
    message.error('搜索失败：' + e);
  } finally {
    loading.value = false;
  }
}

function handleEditGroup(group: any) {
  editingGroup.value = group;
  groupForm.value.name = group.name;
  showGroupModal.value = true;
}

async function handleDeleteGroup(group: any) {
  Modal.confirm({
    title: '确认删除分组？',
    content: `删除分组"${group.name}"后，该分组下的所有密码将移动到其他分组。`,
    okText: '确认',
    okType: 'danger',
    cancelText: '取消',
    onOk: async () => {
      try {
        await deleteGroup(group.id);
        await saveVault();
        await loadGroups();
        if (selectedGroupId.value === group.id) {
          selectedKey.value = 'all';
          selectedGroupId.value = '';
          await loadAllEntries();
        }
        message.success('删除成功');
      } catch (e: any) {
        message.error('删除失败：' + e);
      }
    }
  });
}

async function handleSaveGroup() {
  if (!groupForm.value.name) {
    message.error('请输入分组名称');
    return;
  }
  try {
    if (editingGroup.value) {
      await updateGroup(editingGroup.value.id, groupForm.value.name);
    } else {
      await createGroup(groupForm.value.name, null);
    }
    await saveVault();
    await loadGroups();
    showGroupModal.value = false;
    groupForm.value.name = '';
    editingGroup.value = null;
    message.success(editingGroup.value ? '更新成功' : '创建成功');
  } catch (e: any) {
    message.error('操作失败：' + e);
  }
}

function handleEdit(entry: any) {
  editingEntry.value = entry;
  entryForm.value = {
    title: entry.title,
    username: entry.username || '',
    password: entry.password,
    url: entry.url || '',
    notes: entry.notes || '',
    icon: entry.icon || '',
    group_id: entry.group_id,
  };
  showEntryModal.value = true;
}

async function handleSaveEntry() {
  if (!entryForm.value.title || !entryForm.value.password) {
    message.error('请填写标题和密码');
    return;
  }
  try {
    if (editingEntry.value) {
      await updateEntry(
        editingEntry.value.id,
        entryForm.value.title,
        entryForm.value.username || null,
        entryForm.value.password,
        entryForm.value.url || null,
        entryForm.value.notes || null,
        entryForm.value.icon || null
      );
    } else {
      await createEntry(
        entryForm.value.group_id,
        entryForm.value.title,
        entryForm.value.username || null,
        entryForm.value.password
      );
    }
    await saveVault();
    await loadAllEntries();
    showEntryModal.value = false;
    resetEntryForm();
    message.success(editingEntry.value ? '更新成功' : '创建成功');
  } catch (e: any) {
    message.error('操作失败：' + e);
  }
}

async function handleFetchIcon() {
  if (!entryForm.value.url) {
    message.error('请先输入网址');
    return;
  }
  fetchingIcon.value = true;
  try {
    const iconUrl = await fetchWebsiteIcon(entryForm.value.url);
    entryForm.value.icon = iconUrl;
    message.success('图标获取成功');
  } catch (e: any) {
    message.error('获取图标失败：' + e);
  } finally {
    fetchingIcon.value = false;
  }
}

async function handleDelete(id: string) {
  Modal.confirm({
    title: '确认删除密码？',
    content: '密码将移至回收站，可在30天内恢复。',
    okText: '确认',
    okType: 'danger',
    cancelText: '取消',
    onOk: async () => {
      try {
        await deleteEntry(id);
        await saveVault();
        await loadAllEntries();
        message.success('已移至回收站');
      } catch (e: any) {
        message.error('删除失败：' + e);
      }
    }
  });
}

async function handleRestore(id: string) {
  try {
    await restoreEntry(id);
    await saveVault();
    await loadTrash();
    message.success('恢复成功');
  } catch (e: any) {
    message.error('恢复失败：' + e);
  }
}

async function handlePermanentDelete(id: string) {
  Modal.confirm({
    title: '确认永久删除？',
    content: '此操作无法撤销！',
    okText: '确认',
    okType: 'danger',
    cancelText: '取消',
    onOk: async () => {
      try {
        await permanentDeleteEntry(id);
        await saveVault();
        await loadTrash();
        message.success('永久删除成功');
      } catch (e: any) {
        message.error('删除失败：' + e);
      }
    }
  });
}

async function copyPassword(password: string) {
  try {
    const settings = JSON.parse(localStorage.getItem('appSettings') || '{}');
    const timeout = settings.clipboardTimeout || 30;
    await copyPasswordWithTimeout(password, timeout);
    message.success(`密码已复制到剪贴板，${timeout}秒后自动清空`);
  } catch (e: any) {
    message.error('复制失败：' + e);
  }
}

async function copyUsername(username: string | null) {
  if (!username) {
    message.warning('该密码没有用户名');
    return;
  }
  try {
    const settings = JSON.parse(localStorage.getItem('appSettings') || '{}');
    const timeout = settings.clipboardTimeout || 30;
    await copyPasswordWithTimeout(username, timeout);
    message.success(`用户名已复制到剪贴板，${timeout}秒后自动清空`);
  } catch (e: any) {
    message.error('复制失败：' + e);
  }
}

async function handleLock() {
  try {
    await lockVault();
    window.location.reload();
  } catch (e: any) {
    message.error('锁定失败：' + e);
  }
}

function handleSettingsChanged(settings: any) {
  // 应用设置变更
  console.log('Settings changed:', settings);
}

function resetEntryForm() {
  entryForm.value = {
    title: '',
    username: '',
    password: '',
    url: '',
    notes: '',
    icon: '',
    group_id: groups.value[0]?.id || '',
  };
  editingEntry.value = null;
}

function formatDate(timestamp: number | null) {
  if (!timestamp) return '';
  const date = new Date(timestamp * 1000);
  return date.toLocaleString('zh-CN');
}

function getColorFromText(text: string) {
  const colors = [
    '#f56a00', '#7265e6', '#ffbf00', '#00a2ae', '#52c41a',
    '#1890ff', '#722ed1', '#eb2f96', '#fa8c16', '#13c2c2'
  ];
  let hash = 0;
  for (let i = 0; i < text.length; i++) {
    hash = text.charCodeAt(i) + ((hash << 5) - hash);
  }
  return colors[Math.abs(hash) % colors.length];
}
</script>

<style scoped>
.main-layout {
  height: 100vh;
  overflow: hidden;
}

.sider {
  border-right: 1px solid #f0f0f0;
  height: 100vh;
  overflow-y: auto;
}

.sider :deep(.ant-menu-item),
.sider :deep(.ant-menu-submenu-title) {
  display: flex;
  align-items: center;
}

.sider :deep(.group-menu-item) {
  display: flex !important;
  align-items: center !important;
  padding-left: 48px !important;
}

.sider :deep(.group-menu-item .ant-menu-title-content) {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.logo-header {
  height: 64px;
  display: flex;
  align-items: center;
  justify-content: center;
  border-bottom: 1px solid #f0f0f0;
  gap: 8px;
}

.logo-icon {
  font-size: 24px;
  color: #1890ff;
}

.logo-text {
  font-size: 20px;
  font-weight: 600;
  color: #1a1a1a;
}

.group-name {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: #262626;
  font-size: 14px;
}

.group-actions {
  display: none;
  gap: 6px;
  align-items: center;
  flex-shrink: 0;
}

.group-menu-item:hover .group-actions {
  display: flex !important;
}

.group-action-icon {
  font-size: 14px;
  padding: 4px;
  border-radius: 4px;
  cursor: pointer;
  color: #8c8c8c;
  transition: all 0.2s;
  background: transparent;
}

.group-action-icon:hover {
  color: #1890ff;
  background: rgba(24, 144, 255, 0.1);
}

.group-action-icon.delete-icon:hover {
  color: #ff4d4f;
  background: rgba(255, 77, 79, 0.1);
}

.header {
  background: white;
  border-bottom: 1px solid #f0f0f0;
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 24px;
  height: 64px;
  flex-shrink: 0;
}

.header-actions {
  display: flex;
  gap: 8px;
}

.content {
  padding: 0;
  background: #f5f5f5;
  height: calc(100vh - 64px);
  overflow: hidden;
}

.password-list-container {
  height: 100%;
  overflow-y: auto;
  padding: 24px;
}

.password-list {
  background: transparent;
  border-radius: 0;
  padding: 0;
}

.password-item {
  border: 1px solid #e8e8e8;
  border-radius: 12px;
  padding: 16px 20px !important;
  margin-bottom: 16px;
  background: white;
  cursor: pointer;
  transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
  display: flex;
  align-items: center;
}

.password-item:hover {
  transform: translateY(-4px);
  box-shadow: 0 12px 24px rgba(0, 0, 0, 0.12);
  border-color: #1890ff;
}

.password-item:hover .password-actions {
  opacity: 1;
}

.password-item.selected-item {
  border-color: #1890ff;
  background-color: #e6f7ff;
  box-shadow: 0 4px 12px rgba(24, 144, 255, 0.15);
}

.password-actions {
  display: flex;
  align-items: center;
  gap: 4px;
  opacity: 0;
  transition: opacity 0.2s ease;
  flex-shrink: 0;
}

.password-item.selected-item .password-actions {
  opacity: 1;
}

.action-btn {
  width: 32px;
  height: 32px;
  border-radius: 8px;
  color: #8c8c8c;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.2s;
}

.action-btn:hover {
  color: #1890ff;
  background: rgba(24, 144, 255, 0.1);
}

.action-btn-danger:hover {
  color: #ff4d4f;
  background: rgba(255, 77, 79, 0.1);
}

.password-title-row {
  display: flex;
  align-items: baseline;
  gap: 12px;
}

.password-title {
  font-size: 16px;
  font-weight: 500;
  color: #1a1a1a;
}

.password-url {
  color: #8c8c8c;
  font-size: 12px;
  font-weight: normal;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  max-width: 300px;
  flex-shrink: 1;
}

.password-username {
  color: #595959;
  font-size: 14px;
}

.trash-item {
  opacity: 0.7;
}

.trash-item:hover {
  opacity: 1;
}
</style>
