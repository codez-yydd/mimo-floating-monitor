<template>
  <div class="chart-container">
    <div class="chart-header">
      <span class="chart-title">Token 消耗趋势</span>
      <span class="chart-subtitle">{{ mode === 'day' ? '按日统计' : '按月统计' }}</span>
    </div>
    <div class="chart-wrap" ref="chartRef"></div>
  </div>
</template>

<script setup lang="ts">
import { ref, watch, onMounted, onUnmounted, computed } from 'vue'
import * as echarts from 'echarts/core'
import { BarChart, LineChart } from 'echarts/charts'
import { GridComponent, TooltipComponent } from 'echarts/components'
import { CanvasRenderer } from 'echarts/renderers'
import { formatTokenDetail } from '../utils/formatCredits'

echarts.use([BarChart, LineChart, GridComponent, TooltipComponent, CanvasRenderer])

export interface ModelTokenDetail {
  model: string
  totalToken: number
  inputHitToken: number
  inputMissToken: number
  outputToken: number
  requestCount: number
}

export interface ChartItem { label: string; value: number; models?: ModelTokenDetail[] }

const props = defineProps<{ mode: 'day' | 'month'; data: ChartItem[] }>()
const chartRef = ref<HTMLElement>()
let chart: echarts.ECharts | null = null

function abbrev(n: number): string {
  if (n >= 1e9) return (n / 1e9).toFixed(1).replace(/\.0$/, '') + 'B'
  if (n >= 1e6) return (n / 1e6).toFixed(1).replace(/\.0$/, '') + 'M'
  if (n >= 1e3) return (n / 1e3).toFixed(1).replace(/\.0$/, '') + 'K'
  return String(n)
}

const option = computed(() => {
  const items = props.data
  const labels = items.map(d => d.label)
  const values = items.map(d => d.value)
  const isBar = props.mode === 'day'

  return {
    animation: true,
    animationDuration: 500,
    animationEasing: 'cubicOut' as const,
    backgroundColor: 'transparent',
    grid: { left: 4, right: 4, top: 4, bottom: 22, containLabel: false },
    tooltip: {
      trigger: 'axis' as const,
      backgroundColor: 'rgba(15, 23, 42, 0.95)',
      borderColor: 'rgba(94, 234, 212, 0.35)',
      borderWidth: 1,
      borderRadius: 10,
      padding: [10, 14],
      confine: true,
      extraCssText: 'max-width: 360px;',
      textStyle: {
        color: '#e5e7eb',
        fontSize: 11,
        fontFamily: 'Inter, -apple-system, system-ui, sans-serif',
      },
      formatter: (params: any) => {
        const p = Array.isArray(params) ? params[0] : params
        const idx = p.dataIndex
        const raw = p.value as number
        const detail = formatTokenDetail(raw)
        const item = items[idx]
        const dateStr = isBar ? formatDayLabel(item.label) : item.label
        const models = item.models
        if (models && models.length) {
          const header = `<div style="display:flex;align-items:center;gap:6px;font-size:9px;color:#64748b;margin:5px 0 2px;padding-bottom:3px;border-bottom:1px solid rgba(94,234,212,0.1)">
            <span style="min-width:80px;flex-shrink:0"></span>
            <span style="min-width:42px;text-align:right"><span style="color:#a5f3fc">●</span> 命中</span>
            <span style="min-width:42px;text-align:right"><span style="color:#fde68a">●</span> 未命中</span>
            <span style="min-width:38px;text-align:right"><span style="color:#c4b5fd">●</span> 输出</span>
            <span style="text-align:right">请求</span>
          </div>`
          const rows = models.map((m: ModelTokenDetail) =>
            `<div style="display:flex;align-items:center;gap:6px;font-size:10px;padding:2px 0;border-top:1px solid rgba(94,234,212,0.08)">
              <span style="color:#67e8f9;font-weight:600;min-width:80px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;flex-shrink:0" title="${m.model}">${m.model}</span>
              <span style="color:#a5f3fc;font-variant-numeric:tabular-nums;min-width:42px;text-align:right">${abbrev(m.inputHitToken)}</span>
              <span style="color:#fde68a;font-variant-numeric:tabular-nums;min-width:42px;text-align:right">${abbrev(m.inputMissToken)}</span>
              <span style="color:#c4b5fd;font-variant-numeric:tabular-nums;min-width:38px;text-align:right">${abbrev(m.outputToken)}</span>
              <span style="color:#94a3b8;font-variant-numeric:tabular-nums;text-align:right">${m.requestCount}</span>
            </div>`
          ).join('')
          return `<div style="margin-bottom:4px;font-size:12px;font-weight:600;color:#5eead4">${dateStr}</div>
                  <div style="display:flex;justify-content:space-between;align-items:baseline;margin-bottom:2px">
                    <span style="font-size:10px;color:#94a3b8">总消耗</span>
                    <span style="font-size:13px;font-weight:700;color:#e5e7eb;font-variant-numeric:tabular-nums">${detail.full}</span>
                  </div>
                  ${header}${rows}`
        }
        return `<div style="margin-bottom:6px;font-size:12px;font-weight:600;color:#5eead4">${dateStr}</div>
                <div style="font-size:11px;color:#94a3b8;margin-bottom:4px">消耗 Token</div>
                <div style="font-size:14px;font-weight:700;color:#e5e7eb;margin-bottom:3px;font-variant-numeric:tabular-nums">${detail.full}</div>
                <div style="font-size:11px;color:#64748b">≈${detail.million}</div>
                <div style="font-size:11px;color:#64748b">≈${detail.billion}</div>`
      },
      axisPointer: {
        type: 'shadow' as const,
        shadowStyle: { color: 'rgba(94, 234, 212, 0.05)' },
      },
    },
    xAxis: {
      type: 'category' as const,
      data: labels.map(l => isBar ? formatDayAxis(l) : l),
      axisTick: { show: false },
      axisLine: { show: false },
      axisLabel: {
        color: 'rgba(148, 163, 184, 0.4)',
        fontSize: 9,
        fontFamily: 'Inter, -apple-system, sans-serif',
        interval: isBar ? 1 : 0,
      },
    },
    yAxis: { type: 'value' as const, show: false },
    series: [
      isBar
        ? {
            type: 'bar' as const,
            data: values,
            barWidth: '55%',
            itemStyle: {
              borderRadius: [3, 3, 0, 0],
              color: new echarts.graphic.LinearGradient(0, 0, 0, 1, [
                { offset: 0, color: 'rgba(94, 234, 212, 0.8)' },
                { offset: 1, color: 'rgba(96, 165, 250, 0.35)' },
              ]),
            },
            emphasis: {
              itemStyle: {
                color: new echarts.graphic.LinearGradient(0, 0, 0, 1, [
                  { offset: 0, color: 'rgba(94, 234, 212, 1)' },
                  { offset: 0.5, color: 'rgba(94, 234, 212, 0.7)' },
                  { offset: 1, color: 'rgba(96, 165, 250, 0.5)' },
                ]),
                shadowColor: 'rgba(94, 234, 212, 0.3)',
                shadowBlur: 10,
              },
            },
          }
        : {
            type: 'line' as const,
            data: values,
            smooth: true,
            symbol: 'circle',
            symbolSize: 6,
            lineStyle: { color: '#5eead4', width: 2 },
            itemStyle: { color: '#0c1222', borderColor: '#5eead4', borderWidth: 2 },
            emphasis: {
              itemStyle: {
                color: '#5eead4', borderColor: '#fff', borderWidth: 2,
                shadowColor: 'rgba(94,234,212,0.5)', shadowBlur: 8,
              },
            },
            areaStyle: {
              color: new echarts.graphic.LinearGradient(0, 0, 0, 1, [
                { offset: 0, color: 'rgba(94, 234, 212, 0.2)' },
                { offset: 1, color: 'rgba(94, 234, 212, 0.01)' },
              ]),
            },
          },
    ],
  }
})

function formatDayLabel(day: string): string {
  const now = new Date()
  const mm = String(now.getMonth() + 1).padStart(2, '0')
  return `${mm}-${day.padStart(2, '0')}`
}

function formatDayAxis(day: string): string {
  return day.padStart(2, '0')
}

function render() {
  if (!chart || !props.data.length) return
  chart.setOption(option.value, true)
}

function initChart() {
  if (!chartRef.value) return
  chart = echarts.init(chartRef.value, undefined, { renderer: 'canvas' })
  render()
}

function handleResize() { chart?.resize() }

watch(() => [props.data, props.mode], render, { deep: true })

onMounted(() => {
  initChart()
  window.addEventListener('resize', handleResize)
})

onUnmounted(() => {
  window.removeEventListener('resize', handleResize)
  chart?.dispose()
  chart = null
})
</script>

<style scoped>
.chart-container {
  flex: 1; min-height: 0;
  display: flex; flex-direction: column; gap: 2px;
}
.chart-header { display: flex; align-items: baseline; gap: 6px; }
.chart-title {
  font-size: 11px; font-weight: 600; color: var(--mimo-text);
  letter-spacing: 0.3px;
}
.chart-subtitle {
  font-size: 9px; color: var(--mimo-muted); opacity: 0.5;
}
.chart-wrap { flex: 1; min-height: 0; }
</style>
