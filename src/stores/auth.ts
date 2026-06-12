import { defineStore } from 'pinia';
import { ref } from 'vue';

export const useAuthStore = defineStore('auth', () => {
  const isUnlocked = ref(false);
  const vaultPath = ref('');

  function setUnlocked(value: boolean) {
    isUnlocked.value = value;
  }

  function setVaultPath(path: string) {
    vaultPath.value = path;
  }

  return {
    isUnlocked,
    vaultPath,
    setUnlocked,
    setVaultPath,
  };
});
