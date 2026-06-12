import { invoke } from '@tauri-apps/api/core';

export async function createVault(path: string, password: string) {
  return await invoke('create_vault', { path, password });
}

export async function unlockVault(path: string, password: string) {
  return await invoke('unlock_vault', { path, password });
}

export async function lockVault() {
  return await invoke('lock_vault');
}

export async function isUnlocked(): Promise<boolean> {
  return await invoke('is_unlocked');
}

export async function isWindowsHelloAvailable(): Promise<boolean> {
  return await invoke('is_windows_hello_available');
}

export async function authenticateWindowsHello(): Promise<boolean> {
  return await invoke('authenticate_windows_hello');
}

export async function createGroup(name: string, parentId?: string) {
  return await invoke('create_group', { name, parentId });
}

export async function listGroups() {
  return await invoke('list_groups');
}

export async function createEntry(groupId: string, title: string, username: string | null, password: string) {
  return await invoke('create_entry', { groupId, title, username, password });
}

export async function listEntries(groupId: string) {
  return await invoke('list_entries', { groupId });
}

export async function searchEntries(query: string) {
  return await invoke('search_entries', { query });
}

export async function updateEntry(id: string, title?: string, username?: string, password?: string, url?: string, notes?: string, icon?: string) {
  return await invoke('update_entry', { id, title, username, password, url, notes, icon });
}

export async function deleteEntry(id: string) {
  return await invoke('delete_entry', { id });
}

export async function saveVault() {
  return await invoke('save_vault');
}

export async function generatePassword(options: any) {
  return await invoke('generate_password', { options });
}

export async function calculatePasswordStrength(password: string): Promise<number> {
  return await invoke('calculate_password_strength', { password });
}

export async function copyPasswordWithTimeout(password: string, timeoutSecs: number) {
  return await invoke('copy_password_with_timeout', { password, timeoutSecs });
}

export async function autoFillPassword(username: string | null, password: string) {
  return await invoke('auto_fill_password', { username, password });
}

export async function storeWindowsHelloKey(vaultPath: string) {
  return await invoke('store_windows_hello_key', { vaultPath });
}

export async function unlockVaultWithWindowsHello(path: string) {
  return await invoke('unlock_vault_with_windows_hello', { path });
}

export async function removeWindowsHelloKey(vaultPath: string) {
  return await invoke('remove_windows_hello_key', { vaultPath });
}

export async function updateGroup(id: string, name: string) {
  return await invoke('update_group', { id, name });
}

export async function deleteGroup(id: string) {
  return await invoke('delete_group', { id });
}

export async function listTrash() {
  return await invoke('list_trash');
}

export async function restoreEntry(id: string) {
  return await invoke('restore_entry', { id });
}

export async function permanentDeleteEntry(id: string) {
  return await invoke('permanent_delete_entry', { id });
}

export async function cleanupTrash() {
  return await invoke('cleanup_trash');
}

export async function fetchWebsiteIcon(url: string): Promise<string> {
  return await invoke('fetch_website_icon', { url });
}
