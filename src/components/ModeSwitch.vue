<template>
  <div class="mode-switch">
    <div class="segment">
      <button
        :class="['seg-btn', { active: modelValue === 'day' }]"
        @click="$emit('update:modelValue', 'day')"
      >日</button>
      <button
        :class="['seg-btn', { active: modelValue === 'month' }]"
        @click="$emit('update:modelValue', 'month')"
      >月</button>
    </div>
    <button class="refresh-icon" @click="$emit('refresh')" :disabled="loading" title="刷新图表">
      <svg :class="{ spinning: loading }" width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round">
        <polyline points="23 4 23 10 17 10" /><polyline points="1 20 1 14 7 14" />
        <path d="M3.51 9a9 9 0 0 1 14.85-3.36L23 10M1 14l4.64 4.36A9 9 0 0 0 20.49 15" />
      </svg>
    </button>
  </div>
</template>

<script setup lang="ts">
defineProps<{ modelValue: 'day' | 'month'; loading: boolean }>()
defineEmits<{ 'update:modelValue': [v: 'day' | 'month']; refresh: [] }>()
</script>

<style scoped>
.mode-switch { display: flex; align-items: center; gap: 6px; }
.segment {
  display: flex; background: rgba(255,255,255,0.04);
  border: 1px solid rgba(255,255,255,0.06);
  border-radius: 6px; overflow: hidden;
}
.seg-btn {
  font-size: 11px; padding: 3px 12px; line-height: 1.2;
  background: transparent; border: none; color: var(--mimo-muted);
  cursor: pointer; transition: all 0.2s;
  -webkit-app-region: no-drag; app-region: no-drag;
}
.seg-btn.active {
  background: linear-gradient(135deg, rgba(94,234,212,0.15), rgba(96,165,250,0.15));
  color: var(--mimo-primary); font-weight: 600;
}
.seg-btn:hover:not(.active) { color: var(--mimo-text); }

.refresh-icon {
  width: 24px; height: 24px; display: flex; align-items: center; justify-content: center;
  background: rgba(255,255,255,0.04); border: 1px solid rgba(255,255,255,0.06);
  border-radius: 6px; color: var(--mimo-muted); cursor: pointer;
  transition: all 0.2s;
  -webkit-app-region: no-drag; app-region: no-drag;
}
.refresh-icon:hover { color: var(--mimo-primary); border-color: rgba(94,234,212,0.2); }
.refresh-icon:disabled { opacity: 0.4; cursor: default; }
.spinning { animation: spin 0.8s linear infinite; }
@keyframes spin { to { transform: rotate(360deg); } }
</style>
