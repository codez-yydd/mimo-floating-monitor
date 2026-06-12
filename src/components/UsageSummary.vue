<template>
  <div class="summary">
    <div class="summary-header">
      <div class="header-left">
        <span class="summary-title">MiMo Token 额度</span>
        <span class="summary-subtitle">本月额度使用情况</span>
      </div>
      <span class="summary-percent">{{ percent ?? '--' }}%</span>
    </div>
    <div class="summary-stats">
      <div class="stat">
        <span class="stat-label">已使用</span>
        <span class="stat-value" :title="formatCreditsFull(used)">{{ formatCreditsShort(used) }}</span>
        <span class="stat-sub">{{ formatCreditsFull(used) }}</span>
      </div>
      <div class="stat">
        <span class="stat-label">剩余额度</span>
        <span class="stat-value" :title="formatCreditsFull(balance)">{{ formatCreditsShort(balance) }}</span>
        <span class="stat-sub">{{ formatCreditsFull(balance) }}</span>
      </div>
      <div class="stat">
        <span class="stat-label">总额度</span>
        <span class="stat-value" :title="formatCreditsFull(total)">{{ formatCreditsShort(total) }}</span>
        <span class="stat-sub">{{ formatCreditsFull(total) }}</span>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { formatCreditsShort, formatCreditsFull } from '../utils/formatCredits'

defineProps<{
  percent: number | null
  used: number | undefined
  balance: number | undefined
  total: number | undefined
}>()
</script>

<style scoped>
.summary { display: flex; flex-direction: column; gap: 8px; }
.summary-header { display: flex; justify-content: space-between; align-items: flex-start; }
.header-left { display: flex; flex-direction: column; gap: 1px; }
.summary-title {
  font-size: 13px; font-weight: 600; color: var(--mimo-text);
  letter-spacing: 0.3px;
}
.summary-subtitle {
  font-size: 10px; color: var(--mimo-muted); letter-spacing: 0.5px;
}
.summary-percent {
  font-size: 28px; font-weight: 700; line-height: 1;
  background: linear-gradient(135deg, var(--mimo-primary), var(--mimo-secondary));
  -webkit-background-clip: text; -webkit-text-fill-color: transparent;
}
.summary-stats { display: flex; justify-content: space-between; gap: 12px; }
.stat { display: flex; flex-direction: column; gap: 2px; }
.stat-label {
  font-size: 12px; color: var(--mimo-muted); letter-spacing: 1px;
  font-weight: 500; opacity: 0.65;
}
.stat-value {
  font-size: 18px; font-weight: 600; color: var(--mimo-text);
  font-variant-numeric: tabular-nums; cursor: help;
}
.stat-sub {
  font-size: 11px; color: var(--mimo-muted); opacity: 0.45;
  font-variant-numeric: tabular-nums;
}
</style>
