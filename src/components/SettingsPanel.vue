<template>
  <el-form
    ref="formRef"
    :model="form"
    label-position="top"
    class="settings-form"
  >
    <el-form-item label="Cookie" required>
      <el-input
        v-model="form.cookie"
        type="textarea"
        :rows="3"
        placeholder="xiaomichatbot_ph=...; api-platform_serviceToken=...; userId=..."
        size="small"
      />
      <div class="form-tip">
        在 MiMo 控制台页面按 F12 打开开发者工具并刷新页面，在 Network 中找到
        GET https://platform.xiaomimimo.com/api/v1/tokenPlan/usage 请求，
        于 Request Headers 中复制 Cookie 字段的值即可。
      </div>
    </el-form-item>

    <el-form-item label="刷新间隔（秒）">
      <el-input-number
        v-model="form.refreshIntervalSeconds"
        :min="10"
        :max="3600"
        :step="10"
        size="small"
        style="width: 100%"
      />
    </el-form-item>

    <el-form-item label="点击穿透">
      <el-switch v-model="form.clickThrough" size="small" />
      <div class="form-tip">开启后鼠标点击穿透悬浮窗，通过托盘可关闭</div>
    </el-form-item>

    <el-form-item label="开机启动">
      <el-switch v-model="form.autoStart" size="small" @change="onAutoStartChange" />
    </el-form-item>

    <el-form-item label="始终置顶">
      <el-switch v-model="form.alwaysOnTop" size="small" />
    </el-form-item>

    <el-form-item label="背景透明">
      <div class="transparency-row">
        <el-slider
          v-model="form.transparency"
          :min="0"
          :max="100"
          :step="1"
          :show-tooltip="true"
          :format-tooltip="formatTransparency"
          size="small"
          @input="onTransparencyInput"
        />
        <span class="transparency-value">{{ form.transparency }}%</span>
      </div>
      <div class="form-tip">0% 完全不透明，100% 完全透明（作用于悬浮窗）</div>
    </el-form-item>
  </el-form>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from 'vue'
import { ElMessage } from 'element-plus'
import { invoke } from '@tauri-apps/api/core'
import { useUsageStore } from '../stores/usageStore'
import type { AppConfig } from '../types/usage'

const DEFAULT_API_URL = 'https://platform.xiaomimimo.com/api/v1/tokenPlan/usage'

const store = useUsageStore()
const formRef = ref()

const form = reactive<AppConfig>({
  apiUrl: DEFAULT_API_URL,
  cookie: '',
  authorization: '',
  refreshIntervalSeconds: 60,
  clickThrough: false,
  transparency: 80,
  apiPlatformPh: '',
  autoStart: false,
  alwaysOnTop: true,
})

let transparencyTimer: ReturnType<typeof setTimeout> | null = null

async function loadForm() {
  await store.loadConfig()
  Object.assign(form, store.config)
  if (!form.apiUrl) form.apiUrl = DEFAULT_API_URL
  try {
    form.autoStart = await invoke<boolean>('get_autostart')
  } catch { /* ignore */ }
}

onMounted(() => {
  void loadForm()
})

async function onAutoStartChange(val: boolean | string | number) {
  const enabled = Boolean(val)
  try {
    await invoke('set_autostart', { enabled })
    ElMessage.success(enabled ? '已开启开机启动' : '已关闭开机启动')
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e)
    ElMessage.error('设置失败: ' + msg)
    form.autoStart = !enabled
  }
}

function formatTransparency(val: number) {
  return `${val}%`
}

function onTransparencyInput(val: number | number[]) {
  const level = Math.round(Number(Array.isArray(val) ? val[0] : val))
  if (transparencyTimer) clearTimeout(transparencyTimer)
  transparencyTimer = setTimeout(async () => {
    try {
      await invoke('set_transparency', { level })
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      ElMessage.error('设置透明背景失败: ' + msg)
    }
  }, 120)
}

async function save() {
  if (!form.cookie) {
    ElMessage.warning('请填写 Cookie')
    throw new Error('validation')
  }

  form.apiUrl = form.apiUrl || DEFAULT_API_URL
  await store.saveConfig({ ...form })
  await invoke('set_click_through', { enabled: form.clickThrough })
  await invoke('set_always_on_top', { enabled: form.alwaysOnTop })
  ElMessage.success('配置已保存')
}

async function testConnection() {
  if (!form.cookie) {
    ElMessage.warning('请先填写 Cookie')
    return
  }

  form.apiUrl = form.apiUrl || DEFAULT_API_URL
  await store.saveConfig({ ...form })
  await store.refreshUsage()

  if (store.lastError) {
    ElMessage.error('连接失败: ' + store.lastError)
  } else {
    ElMessage.success('连接成功')
  }
}

defineExpose({ save, testConnection })
</script>

<style scoped>
.settings-form :deep(.el-form-item__label) {
  color: rgba(160, 180, 200, 0.8);
  font-size: 11px;
}

.form-tip {
  font-size: 10px;
  color: rgba(120, 140, 160, 0.5);
  margin-top: 4px;
  line-height: 1.5;
}

.transparency-row {
  display: flex;
  align-items: center;
  gap: 12px;
  width: 100%;
}

.transparency-row :deep(.el-slider) {
  flex: 1;
}

.transparency-value {
  min-width: 36px;
  font-size: 12px;
  color: #94a3b8;
  font-variant-numeric: tabular-nums;
  text-align: right;
}

.settings-form :deep(.el-input__wrapper),
.settings-form :deep(.el-textarea__inner) {
  background: rgba(30, 30, 50, 0.8);
  border: 1px solid rgba(100, 200, 255, 0.12);
  box-shadow: none;
  color: #e0e6ed;
}

.settings-form :deep(.el-input__wrapper:hover),
.settings-form :deep(.el-textarea__inner:hover) {
  border-color: rgba(100, 200, 255, 0.3);
}

.settings-form :deep(.el-input__wrapper.is-focus),
.settings-form :deep(.el-textarea__inner:focus) {
  border-color: rgba(92, 224, 216, 0.5);
  box-shadow: 0 0 0 1px rgba(92, 224, 216, 0.15);
}

.settings-form :deep(.el-input__inner) {
  color: #e0e6ed;
}

.settings-form :deep(.el-input__inner::placeholder),
.settings-form :deep(.el-textarea__inner::placeholder) {
  color: rgba(120, 140, 160, 0.5);
}
</style>
