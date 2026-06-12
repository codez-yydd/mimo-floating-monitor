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
        @blur="onCookieBlur"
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
        @change="onRefreshIntervalChange"
      />
    </el-form-item>

    <el-form-item label="点击穿透">
      <el-switch v-model="form.clickThrough" size="small" @change="onClickThroughChange" />
      <div class="form-tip">开启后鼠标点击穿透悬浮窗，通过托盘可关闭</div>
    </el-form-item>

    <el-form-item label="开机启动">
      <el-switch v-model="form.autoStart" size="small" @change="onAutoStartChange" />
    </el-form-item>

    <el-form-item label="始终置顶">
      <el-switch v-model="form.alwaysOnTop" size="small" @change="onAlwaysOnTopChange" />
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
      <div class="form-tip">0% 完全不透明，100% 完全透明（作用于悬浮窗），修改后立即生效</div>
    </el-form-item>
  </el-form>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted, onUnmounted } from 'vue'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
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

let unlistenFns: UnlistenFn[] = []
let unlistenFocus: (() => void) | null = null

async function loadForm() {
  await store.loadConfig()
  Object.assign(form, store.config)
  if (!form.apiUrl) form.apiUrl = DEFAULT_API_URL
  try {
    form.autoStart = await invoke<boolean>('get_autostart')
  } catch { /* ignore */ }
}

async function persistConfig() {
  form.apiUrl = form.apiUrl || DEFAULT_API_URL
  await store.saveConfig({ ...form })
}

onMounted(async () => {
  await loadForm()

  const win = getCurrentWindow()
  unlistenFocus = await win.onFocusChanged(({ payload: focused }) => {
    if (focused) void loadForm()
  })

  unlistenFns.push(
    await listen<boolean>('toggle-click-through', (e) => {
      form.clickThrough = e.payload
    }),
    await listen<number>('transparency-changed', (e) => {
      form.transparency = e.payload
    }),
    await listen('config-changed', () => {
      void loadForm()
    }),
  )
})

onUnmounted(() => {
  unlistenFocus?.()
  unlistenFns.forEach((fn) => fn())
})

async function onCookieBlur() {
  if (!form.cookie.trim()) return
  try {
    await persistConfig()
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e)
    ElMessage.error('保存 Cookie 失败: ' + msg)
  }
}

async function onRefreshIntervalChange(val: number | undefined) {
  if (val == null) return
  try {
    await persistConfig()
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e)
    ElMessage.error('保存刷新间隔失败: ' + msg)
    void loadForm()
  }
}

async function onClickThroughChange(val: boolean | string | number) {
  const enabled = Boolean(val)
  try {
    await invoke('set_click_through', { enabled })
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e)
    ElMessage.error('设置点击穿透失败: ' + msg)
    form.clickThrough = !enabled
  }
}

async function onAlwaysOnTopChange(val: boolean | string | number) {
  const enabled = Boolean(val)
  try {
    await invoke('set_always_on_top', { enabled })
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e)
    ElMessage.error('设置置顶失败: ' + msg)
    form.alwaysOnTop = !enabled
  }
}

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

async function onTransparencyInput(val: number | number[]) {
  const level = Math.round(Number(Array.isArray(val) ? val[0] : val))
  try {
    await invoke('set_transparency', { level })
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e)
    ElMessage.error('设置透明背景失败: ' + msg)
    void loadForm()
  }
}

async function testConnection() {
  if (!form.cookie) {
    ElMessage.warning('请先填写 Cookie')
    return
  }

  try {
    await persistConfig()
    await store.refreshUsage()
  } catch (e) {
    const msg = e instanceof Error ? e.message : String(e)
    ElMessage.error('保存配置失败: ' + msg)
    return
  }

  if (store.lastError) {
    ElMessage.error('连接失败: ' + store.lastError)
  } else {
    ElMessage.success('连接成功')
  }
}

defineExpose({ testConnection })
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
