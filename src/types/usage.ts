/**
 * MiMo 额度使用快照类型
 * 对应 API 返回的使用情况数据
 */
export type UsageSnapshot = {
  /** 总额度 */
  totalCredits?: number
  /** 已使用额度 */
  usedCredits?: number
  /** 剩余额度 */
  balanceCredits?: number
  /** 已使用百分比（0-100） */
  usedPercent?: number
  /** 今日已使用额度 */
  todayUsedCredits?: number
  /** 最后刷新时间（ISO 字符串） */
  lastRefreshTime?: string
  /** 错误信息，请求失败时有值 */
  errorMessage?: string
  /** 原始 JSON 摘要，字段无法自动识别时保存 */
  debugRawJson?: string
  /** API 类型：mimo 或 generic */
  apiType?: 'mimo' | 'generic'
  /** 是否来自磁盘缓存（前端标记） */
  fromCache?: boolean
}

/**
 * 应用配置类型
 * 持久化到本地的用户配置
 */
export type AppConfig = {
  apiUrl: string
  cookie: string
  authorization: string
  refreshIntervalSeconds: number
  clickThrough: boolean
  /** 透明程度 0-100，0=不透明，100=完全透明 */
  transparency: number
  windowX?: number
  windowY?: number
  apiPlatformPh: string
  autoStart: boolean
  alwaysOnTop: boolean
}

/**
 * Token 消耗明细条目
 */
export type TokenUsageEntry = {
  date: string
  model: string
  totalToken: number
  requestCount: number
  inputHitToken: number
  inputMissToken: number
  outputToken: number
  inputAudioDuration: number
}

/**
 * 用量数据源类型
 * 为后续扩展预留
 */
export type UsageSource = 'mimo' | 'claude-code' | 'codex' | 'scum-server'

/**
 * 统一用量提供者接口
 */
export interface UsageProvider {
  getSnapshot(): Promise<UsageSnapshot>
}
