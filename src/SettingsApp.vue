<template>
  <div class="settings-window">
    <header class="settings-header">
      <h1 class="settings-title">设置</h1>
      <p class="settings-subtitle">MiMo Token Monitor 连接与窗口配置</p>
    </header>

    <main class="settings-body">
      <SettingsPanel ref="panelRef" />
    </main>

    <footer class="settings-footer">
      <el-button size="small" @click="onTest" :loading="testing">测试连接</el-button>
      <div class="footer-right">
        <el-button size="small" @click="onCancel">取消</el-button>
        <el-button size="small" type="primary" @click="onSave" :loading="saving">保存</el-button>
      </div>
    </footer>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import SettingsPanel from './components/SettingsPanel.vue'

const panelRef = ref<InstanceType<typeof SettingsPanel> | null>(null)
const saving = ref(false)
const testing = ref(false)

async function onCancel() {
  await getCurrentWindow().close()
}

async function onSave() {
  if (!panelRef.value) return
  saving.value = true
  try {
    await panelRef.value.save()
    await getCurrentWindow().close()
  } catch (e) {
    if (e instanceof Error && e.message === 'validation') return
    console.error('[settings] 保存失败:', e)
  } finally {
    saving.value = false
  }
}

async function onTest() {
  if (!panelRef.value) return
  testing.value = true
  try {
    await panelRef.value.testConnection()
  } finally {
    testing.value = false
  }
}
</script>

<style>
*, *::before, *::after { margin: 0; padding: 0; box-sizing: border-box; }
html, body, #app {
  width: 100%; height: 100%;
  overflow: hidden;
  color-scheme: dark;
  background: #0b1220;
}
body {
  font-family: Inter, ui-sans-serif, system-ui, -apple-system, 'Segoe UI', sans-serif;
  -webkit-font-smoothing: antialiased;
}
</style>

<style scoped>
.settings-window {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  background: linear-gradient(160deg, #0f172a 0%, #020617 100%);
  color: #e5e7eb;
}

.settings-header {
  padding: 20px 22px 12px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  flex-shrink: 0;
}

.settings-title {
  font-size: 16px;
  font-weight: 600;
  color: #f1f5f9;
}

.settings-subtitle {
  margin-top: 4px;
  font-size: 11px;
  color: rgba(148, 163, 184, 0.7);
}

.settings-body {
  flex: 1;
  overflow-y: auto;
  padding: 16px 22px;
}

.settings-footer {
  flex-shrink: 0;
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 12px 22px 16px;
  border-top: 1px solid rgba(255, 255, 255, 0.06);
}

.footer-right {
  display: flex;
  gap: 8px;
}

.settings-footer :deep(.el-button) {
  background: rgba(40, 40, 60, 0.8);
  border: 1px solid rgba(100, 200, 255, 0.15);
  color: #e0e6ed;
}

.settings-footer :deep(.el-button:hover) {
  border-color: rgba(100, 200, 255, 0.35);
  color: #5ce0d8;
}

.settings-footer :deep(.el-button--primary) {
  background: rgba(92, 224, 216, 0.15);
  border-color: rgba(92, 224, 216, 0.4);
  color: #5ce0d8;
}

.settings-footer :deep(.el-button--primary:hover) {
  background: rgba(92, 224, 216, 0.25);
}
</style>
