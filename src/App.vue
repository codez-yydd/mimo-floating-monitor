<template>
  <div class="app-root">
    <div ref="shellRef" class="card-shell">
      <FloatingCard />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted, watch } from 'vue'
import { listen } from '@tauri-apps/api/event'
import { invoke } from '@tauri-apps/api/core'
import FloatingCard from './components/FloatingCard.vue'
import { useUsageStore } from './stores/usageStore'
import { applyTransparency } from './utils/transparency'
import { useWindowAnimation, ensureWindowVisible } from './composables/useWindowAnimation'

const store = useUsageStore()
const shellRef = ref<HTMLElement | null>(null)
useWindowAnimation(shellRef)
let unlistenFns: Array<() => void> = []

watch(
  () => store.config.transparency,
  (level) => applyTransparency(level),
)

async function openSettingsWindow() {
  try {
    await invoke('open_settings_window')
  } catch (e) {
    console.error('[app] 打开设置窗口失败:', e)
  }
}

onMounted(async () => {
  ensureWindowVisible()
  await store.loadConfig()
  applyTransparency(store.config.transparency)

  if (!store.config.cookie) {
    await openSettingsWindow()
  }

  await store.loadCachedSnapshot()

  if (store.config.cookie) {
    await store.refreshUsage()
    const now = new Date()
    store.fetchTokenUsage(now.getFullYear(), now.getMonth() + 1)
    store.fetchYearlyUsage(now.getFullYear())
  }

  store.startAutoRefresh()

  unlistenFns.push(
    await listen('open-settings', () => { void openSettingsWindow() }),
    await listen('refresh-usage', () => { store.refreshUsage() }),
    await listen<boolean>('toggle-click-through', (e) => {
      store.config.clickThrough = e.payload
    }),
    await listen<number>('transparency-changed', (e) => {
      store.config.transparency = e.payload
      applyTransparency(e.payload)
    }),
    await listen('config-changed', async () => {
      await store.loadConfig()
      applyTransparency(store.config.transparency)
      store.stopAutoRefresh()
      store.startAutoRefresh()
      await store.refreshUsage()
      const now = new Date()
      store.fetchTokenUsage(now.getFullYear(), now.getMonth() + 1)
      store.fetchYearlyUsage(now.getFullYear())
    }),
  )
})

onUnmounted(() => {
  unlistenFns.forEach(fn => fn())
  store.stopAutoRefresh()
})
</script>

<style>
*, *::before, *::after { margin: 0; padding: 0; box-sizing: border-box; }
html, body, #app { width: 100%; height: 100%; overflow: hidden; color-scheme: dark; }
html.is-transparent, body.is-transparent, #app.is-transparent,
html.is-transparent #app, .app-root.is-transparent {
  background: transparent !important;
}
body { font-family: Inter, ui-sans-serif, system-ui, -apple-system, 'Segoe UI', sans-serif; -webkit-font-smoothing: antialiased; }
.app-root {
  width: 100%; height: 100%;
  display: flex; align-items: center; justify-content: center;
  background: rgba(15, 23, 42, var(--bg-opacity, 1));
}
html.is-transparent .app-root {
  background: transparent;
}

.card-shell {
  width: 100%;
  height: 100%;
  transform-origin: center center;
  will-change: transform, opacity;
}
</style>
