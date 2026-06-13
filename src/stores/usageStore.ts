import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { AppConfig, UsageSnapshot, TokenUsageEntry } from '../types/usage'

const DEFAULT_CONFIG: AppConfig = {
  apiUrl: 'https://platform.xiaomimimo.com/api/v1/tokenPlan/usage',
  cookie: '',
  authorization: '',
  refreshIntervalSeconds: 60,
  clickThrough: false,
  transparency: 80,
  apiPlatformPh: '',
  autoStart: false,
  alwaysOnTop: true,
}

export const useUsageStore = defineStore('usage', () => {
  // ---- 状态 ----
  const config = ref<AppConfig>({ ...DEFAULT_CONFIG })
  const snapshot = ref<UsageSnapshot | null>(null)
  const loading = ref(false)
  const lastError = ref<string | null>(null)
  const configLoaded = ref(false)
  const usingCache = ref(false)
  const tokenUsage = ref<TokenUsageEntry[]>([])
  const yearlyUsage = ref<TokenUsageEntry[]>([])
  const tokenUsageLoading = ref(false)
  const chartError = ref<string | null>(null)

  // ---- 自动刷新相关 ----
  let refreshTimer: ReturnType<typeof setInterval> | null = null
  let countdownTimer: ReturnType<typeof setInterval> | null = null
  const countdown = ref(0)

  // ---- 计算属性 ----
  const isConfigured = computed(() => !!config.value.apiUrl)

  const displayPercent = computed(() => {
    if (!snapshot.value) return null
    if (snapshot.value.usedPercent !== undefined) {
      return Math.round(snapshot.value.usedPercent)
    }
    if (
      snapshot.value.totalCredits &&
      snapshot.value.usedCredits !== undefined
    ) {
      return Math.round(
        (snapshot.value.usedCredits / snapshot.value.totalCredits) * 100
      )
    }
    return null
  })

  // ---- 操作 ----

  async function loadConfig() {
    try {
      const saved = await invoke<AppConfig>('get_config')
      config.value = { ...DEFAULT_CONFIG, ...saved }
      configLoaded.value = true
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      console.error('[store] 加载配置失败:', msg)
      config.value = { ...DEFAULT_CONFIG }
      configLoaded.value = true
    }
  }

  async function saveConfig(newConfig: AppConfig) {
    try {
      await invoke('save_config_cmd', { config: newConfig })
      config.value = { ...newConfig }
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      console.error('[store] 保存配置失败')
      throw new Error('保存配置失败: ' + msg)
    }
  }

  /**
   * 加载磁盘缓存的额度快照
   * 用于启动时立即显示上次数据
   */
  async function loadCachedSnapshot() {
    try {
      const cached = await invoke<UsageSnapshot | null>('load_cached_snapshot')
      if (cached && !cached.errorMessage) {
        snapshot.value = { ...cached, fromCache: true }
        usingCache.value = true
      }
    } catch (e) {
      // 缓存加载失败不影响正常流程
    }
  }

  async function refreshUsage() {
    if (!config.value.apiUrl) {
      lastError.value = '请先配置 API 地址'
      return
    }

    loading.value = true
    lastError.value = null

    try {
      const result = await invoke<UsageSnapshot>('fetch_usage')
      snapshot.value = result
      usingCache.value = false

      if (result.errorMessage) {
        lastError.value = result.errorMessage
      }
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      lastError.value = msg
    } finally {
      loading.value = false
      countdown.value = config.value.refreshIntervalSeconds
    }
  }

  /**
   * 保存当前窗口位置到配置
   */
  async function saveWindowPosition() {
    try {
      await invoke('save_window_pos')
    } catch (e) {
      // ignore
    }
  }

  async function fetchTokenUsage(year: number, month?: number) {
    tokenUsageLoading.value = true
    chartError.value = null
    try {
      const entries = await invoke<TokenUsageEntry[]>('fetch_token_usage', { year, month: month ?? null })
      tokenUsage.value = entries
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      chartError.value = msg
    } finally {
      tokenUsageLoading.value = false
    }
  }

  async function fetchYearlyUsage(year: number) {
    try {
      const entries = await invoke<TokenUsageEntry[]>('fetch_token_usage', { year, month: null })
      yearlyUsage.value = entries
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      if (!chartError.value) chartError.value = msg
    }
  }

  function startAutoRefresh() {
    stopAutoRefresh()
    countdown.value = config.value.refreshIntervalSeconds

    countdownTimer = setInterval(() => {
      if (countdown.value > 0) {
        countdown.value--
      }
    }, 1000)

    refreshTimer = setInterval(() => {
      const now = new Date()
      refreshUsage()
      fetchTokenUsage(now.getFullYear(), now.getMonth() + 1)
      fetchYearlyUsage(now.getFullYear())
    }, config.value.refreshIntervalSeconds * 1000)
  }

  function stopAutoRefresh() {
    if (refreshTimer) {
      clearInterval(refreshTimer)
      refreshTimer = null
    }
    if (countdownTimer) {
      clearInterval(countdownTimer)
      countdownTimer = null
    }
  }

  async function setClickThrough(enabled: boolean) {
    try {
      await invoke('set_click_through', { enabled })
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      console.error('[store] 设置点击穿透失败:', msg)
    }
  }

  async function setAlwaysOnTop(enabled: boolean) {
    try {
      await invoke('set_always_on_top', { enabled })
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      console.error('[store] 设置置顶失败:', msg)
    }
  }

  async function snapToCorner() {
    try {
      await invoke('snap_to_corner')
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      console.error('[store] 吸附失败:', msg)
    }
  }

  return {
    config,
    snapshot,
    loading,
    lastError,
    configLoaded,
    usingCache,
    tokenUsage,
    yearlyUsage,
    tokenUsageLoading,
    chartError,
    countdown,
    isConfigured,
    displayPercent,
    loadConfig,
    saveConfig,
    loadCachedSnapshot,
    refreshUsage,
    saveWindowPosition,
    fetchTokenUsage,
    fetchYearlyUsage,
    startAutoRefresh,
    stopAutoRefresh,
    setClickThrough,
    setAlwaysOnTop,
    snapToCorner,
  }
})
