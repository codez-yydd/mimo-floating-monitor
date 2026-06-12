<template>
  <div class="progress-wrap">
    <div class="progress-track">
      <div class="progress-fill" :class="colorClass" :style="{ width: clamped + '%' }"></div>
    </div>
    <span class="progress-label" :class="colorClass">已使用{{ clamped }}%</span>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'

const props = defineProps<{ percent: number | null }>()
const clamped = computed(() => Math.min(100, Math.max(0, Math.round(props.percent ?? 0))))
const colorClass = computed(() => {
  if (clamped.value >= 85) return 'danger'
  if (clamped.value >= 60) return 'warning'
  return 'normal'
})
</script>

<style scoped>
.progress-wrap { display: flex; align-items: center; gap: 8px; width: 100%; }
.progress-track {
  flex: 1; height: 6px; background: rgba(255,255,255,0.06);
  border-radius: 3px; overflow: hidden;
}
.progress-fill {
  height: 100%; border-radius: 3px;
  transition: width 0.8s cubic-bezier(0.4,0,0.2,1);
}
.progress-fill.normal { background: linear-gradient(90deg, #5eead4, #60a5fa); box-shadow: 0 0 8px rgba(94,234,212,0.3); }
.progress-fill.warning { background: linear-gradient(90deg, #fbbf24, #f59e0b); box-shadow: 0 0 8px rgba(251,191,36,0.3); }
.progress-fill.danger { background: linear-gradient(90deg, #f87171, #ef4444); box-shadow: 0 0 8px rgba(248,113,113,0.3); }

.progress-label {
  font-size: 11px; font-weight: 500; min-width: 72px; text-align: right;
  font-variant-numeric: tabular-nums; white-space: nowrap;
}
.progress-label.normal { color: #5eead4; }
.progress-label.warning { color: #fbbf24; }
.progress-label.danger { color: #f87171; }
</style>
