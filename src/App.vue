<template>
  <UnlockPage v-if="!isUnlocked" />
  <MainPage v-else />
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue';
import UnlockPage from './components/UnlockPage.vue';
import MainPage from './components/MainPage.vue';
import { isUnlocked as checkUnlocked } from './utils/api';

const isUnlocked = ref(false);

onMounted(async () => {
  isUnlocked.value = await checkUnlocked();
});
</script>
