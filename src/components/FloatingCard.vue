<template>
  <div class="card" :class="{ 'is-loading': store.loading }" @mousedown="onMouseDown">
    <div v-if="!store.config.cookie" class="card-error" @click="openSettings">
      <span class="error-hint">点击配置 Cookie</span>
    </div>
    <div v-else-if="store.lastError && !store.snapshot" class="card-error" @click="openSettings">
      <span class="error-hint">{{ store.lastError }}</span>
    </div>

    <template v-else>
      <UsageSummary
        :percent="store.displayPercent"
        :used="store.snapshot?.usedCredits"
        :balance="store.snapshot?.balanceCredits"
        :total="store.snapshot?.totalCredits"
      />
      <ProgressBar :percent="store.displayPercent" />
      <TodayUsage />

      <div class="chart-area" data-no-drag>
        <div class="chart-toolbar">
          <ModeSwitch
            v-model="chartMode"
            :loading="store.tokenUsageLoading"
            @refresh="refreshCharts"
          />
        </div>
        <div v-if="store.chartError" class="chart-error">{{ store.chartError }}</div>
        <UsageChart :mode="chartMode" :data="chartData" />
      </div>

      <div class="card-footer">
        <span class="footer-text">
          {{ store.usingCache ? '缓存数据' : refreshText }}
        </span>
        <span v-if="store.lastError" class="error-dot" :title="store.lastError">!</span>
      </div>
    </template>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onUnmounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { useUsageStore } from '../stores/usageStore'
import { formatRefreshTime } from '../utils/formatCredits'
import UsageSummary from './UsageSummary.vue'
import ProgressBar from './ProgressBar.vue'
import ModeSwitch from './ModeSwitch.vue'
import UsageChart from './UsageChart.vue'
import TodayUsage from './TodayUsage.vue'

const store = useUsageStore()
const chartMode = ref<'day' | 'month'>('day')
const appWindow = getCurrentWindow()

const refreshText = computed(() => {
  const elapsed = store.config.refreshIntervalSeconds - store.countdown
  return formatRefreshTime(elapsed)
})

async function openSettings() {
  try {
    await invoke('open_settings_window')
  } catch (e) {
    console.error('[card] 打开设置失败:', e)
  }
}
function refreshCharts() {
  const now = new Date()
  store.fetchTokenUsage(now.getFullYear(), now.getMonth() + 1)
  store.fetchYearlyUsage(now.getFullYear())
}

// ---- 窗口拖拽 ----
let positionSaveTimer: ReturnType<typeof setTimeout> | null = null

function onMouseDown(e: MouseEvent) {
  // 交互区域不触发拖拽
  if ((e.target as HTMLElement).closest('[data-no-drag]')) return
  // 左键才拖拽
  if (e.button !== 0) return
  appWindow.startDragging()
  // 拖拽结束后防抖保存位置
  const onMouseUp = () => {
    window.removeEventListener('mouseup', onMouseUp)
    if (positionSaveTimer) clearTimeout(positionSaveTimer)
    positionSaveTimer = setTimeout(() => {
      store.saveWindowPosition()
    }, 500)
  }
  window.addEventListener('mouseup', onMouseUp, { once: true })
}

// ---- 退出前保存位置 ----
onUnmounted(() => {
  if (positionSaveTimer) clearTimeout(positionSaveTimer)
  // 退出前保存位置
  store.saveWindowPosition()
})

const chartData = computed(() => {
  if (chartMode.value === 'day') {
    const map = new Map<string, { total: number; models: Map<string, { totalToken: number; inputHitToken: number; inputMissToken: number; outputToken: number; requestCount: number }> }>()
    for (const e of store.tokenUsage) {
      const day = String(Number(e.date.slice(8)))
      const prev = map.get(day) ?? { total: 0, models: new Map() }
      prev.total += e.totalToken
      const m = prev.models.get(e.model) ?? { totalToken: 0, inputHitToken: 0, inputMissToken: 0, outputToken: 0, requestCount: 0 }
      m.totalToken += e.totalToken
      m.inputHitToken += e.inputHitToken
      m.inputMissToken += e.inputMissToken
      m.outputToken += e.outputToken
      m.requestCount += e.requestCount
      prev.models.set(e.model, m)
      map.set(day, prev)
    }
    return Array.from(map.entries())
      .sort((a, b) => Number(a[0]) - Number(b[0]))
      .slice(-12)
      .map(([label, d]) => ({
        label,
        value: d.total,
        models: Array.from(d.models.entries()).map(([model, m]) => ({ model, ...m })),
      }))
  } else {
    const map = new Map<string, number>()
    for (const e of store.yearlyUsage) {
      map.set(e.date, (map.get(e.date) ?? 0) + e.totalToken)
    }
    return Array.from(map.entries())
      .sort((a, b) => a[0].localeCompare(b[0]))
      .map(([label, value]) => ({ label: label.replace(/^\d{4}-/, ''), value }))
  }
})
</script>

<style scoped>
.card {
  width: 100%; height: 100%;
  background: linear-gradient(
    145deg,
    rgba(15, 23, 42, var(--card-alpha, 0.92)),
    rgba(2, 6, 23, calc(var(--card-alpha, 0.92) * 1.04))
  );
  border: 1px solid rgba(148, 163, 184, var(--border-alpha, 0.12));
  box-shadow:
    0 18px 55px rgba(0, 0, 0, var(--shadow-alpha, 0.38)),
    inset 0 1px 0 rgba(255, 255, 255, calc(var(--border-alpha, 0.12) * 0.4));
  border-radius: 18px;
  padding: 16px 18px;
  display: flex; flex-direction: column; gap: 10px;
  font-family: Inter, ui-sans-serif, system-ui, -apple-system, 'Segoe UI', sans-serif;
  color: var(--mimo-text);
  user-select: none; -webkit-user-select: none;
  --mimo-primary: #5eead4;
  --mimo-secondary: #60a5fa;
  --mimo-text: #e5e7eb;
  --mimo-muted: #64748b;
  transition: opacity 0.2s, background 0.15s, border-color 0.15s, box-shadow 0.15s;
  cursor: grab;
  overflow: hidden;
}
.card:active { cursor: grabbing; }
.card.is-loading { opacity: 0.7; }

.chart-area {
  flex: 1; min-height: 0;
  display: flex; flex-direction: column; gap: 4px;
  cursor: default;
}
.chart-toolbar { display: flex; align-items: center; }
.chart-error {
  font-size: 10px; color: #fca5a5; padding: 4px 8px;
  background: rgba(239,68,68,0.06); border-radius: 6px;
  word-break: break-all; max-height: 32px; overflow: hidden;
}

.card-footer {
  display: flex; justify-content: space-between; align-items: center;
  margin-top: auto; padding-top: 2px;
}
.footer-text {
  font-size: 9px; color: rgba(100,116,139,0.5);
  font-variant-numeric: tabular-nums;
}
.error-dot {
  width: 12px; height: 12px; border-radius: 50%;
  background: #ef4444; color: #fff; font-size: 8px; font-weight: 700;
  display: inline-flex; align-items: center; justify-content: center;
  cursor: help;
}

.card-error {
  display: flex; align-items: center; justify-content: center;
  height: 100%; cursor: pointer;
}
.error-hint {
  font-size: 13px; color: #fca5a5; text-align: center;
}
</style>
