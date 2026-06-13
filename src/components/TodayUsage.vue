<template>
  <div v-if="hasData" class="today-usage">
    <div class="today-header">
      <span class="today-title">最近消耗</span>
      <span class="today-total">{{ total }}</span>
    </div>
    <div class="today-legend">
      <span class="legend-spacer"></span>
      <span class="legend-item"><span class="dot hit"></span>命中</span>
      <span class="legend-item"><span class="dot miss"></span>未命中</span>
      <span class="legend-item"><span class="dot out"></span>输出</span>
      <span class="legend-item">请求</span>
    </div>
    <div class="today-rows">
      <div v-for="m in modelList" :key="m.model" class="today-row">
        <span class="model-name" :title="m.model">{{ m.model }}</span>
        <span class="cell hit">{{ abbrev(m.inputHitToken) }}</span>
        <span class="cell miss">{{ abbrev(m.inputMissToken) }}</span>
        <span class="cell out">{{ abbrev(m.outputToken) }}</span>
        <span class="cell">{{ m.requestCount }}</span>
      </div>
    </div>
  </div>
  <div v-else-if="store.tokenUsageLoading" class="today-debug">
    加载中...
  </div>
  <div v-else-if="store.chartError" class="today-debug">
    {{ store.chartError }}
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useUsageStore } from '../stores/usageStore'

const store = useUsageStore()

function abbrev(n: number): string {
  if (n >= 1e9) return (n / 1e9).toFixed(1).replace(/\.0$/, '') + 'B'
  if (n >= 1e6) return (n / 1e6).toFixed(1).replace(/\.0$/, '') + 'M'
  if (n >= 1e3) return (n / 1e3).toFixed(1).replace(/\.0$/, '') + 'K'
  return String(n)
}

const latestEntries = computed(() => {
  if (store.tokenUsage.length === 0) return []
  const latestDate = store.tokenUsage.reduce((max, e) => e.date > max ? e.date : max, store.tokenUsage[0].date)
  return store.tokenUsage.filter(e => e.date === latestDate)
})

const hasData = computed(() => latestEntries.value.length > 0)

const total = computed(() => abbrev(latestEntries.value.reduce((s, e) => s + e.totalToken, 0)))

const modelList = computed(() =>
  latestEntries.value.map(e => ({
    model: e.model,
    totalToken: e.totalToken,
    inputHitToken: e.inputHitToken,
    inputMissToken: e.inputMissToken,
    outputToken: e.outputToken,
    requestCount: e.requestCount,
  }))
)
</script>

<style scoped>
.today-usage {
  display: flex; flex-direction: column; gap: 3px;
  padding: 6px 8px;
  background: rgba(94, 234, 212, 0.04);
  border: 1px solid rgba(94, 234, 212, 0.08);
  border-radius: 8px;
}
.today-header {
  display: flex; justify-content: space-between; align-items: baseline;
}
.today-title {
  font-size: 10px; font-weight: 600; color: #5eead4;
  letter-spacing: 0.3px;
}
.today-total {
  font-size: 13px; font-weight: 700; color: var(--mimo-text);
  font-variant-numeric: tabular-nums;
}
.today-legend {
  display: flex; align-items: center; gap: 6px;
  font-size: 9px; color: #64748b;
  padding-bottom: 3px;
  border-bottom: 1px solid rgba(94, 234, 212, 0.08);
}
.legend-spacer { min-width: 80px; flex-shrink: 0; }
.legend-item {
  display: flex; align-items: center; gap: 3px;
  min-width: 42px; justify-content: flex-end; white-space: nowrap;
}
.today-rows { display: flex; flex-direction: column; }
.today-row {
  display: flex; align-items: center; gap: 6px;
  font-size: 10px; padding: 2px 0;
}
.model-name {
  color: #67e8f9; font-weight: 600;
  min-width: 80px; flex-shrink: 0;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.cell {
  font-variant-numeric: tabular-nums; color: var(--mimo-text);
  min-width: 42px; text-align: right; white-space: nowrap;
}
.cell.hit { color: #a5f3fc; min-width: 42px; }
.cell.miss { color: #fde68a; min-width: 42px; }
.cell.out { color: #c4b5fd; min-width: 38px; }
.today-debug {
  font-size: 9px; color: #fbbf24; padding: 4px 8px;
  background: rgba(251, 191, 36, 0.06); border-radius: 6px;
  word-break: break-all; font-family: monospace;
}
</style>
