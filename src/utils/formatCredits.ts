/**
 * 额度格式化工具
 */

/** 短格式：9.13B / 28.87M / 1.23K */
export function formatCreditsShort(value: number | undefined): string {
  if (value === undefined || value === null) return '--'
  if (value >= 1e9) return (value / 1e9).toFixed(2) + 'B'
  if (value >= 1e6) return (value / 1e6).toFixed(2) + 'M'
  if (value >= 1e3) return (value / 1e3).toFixed(2) + 'K'
  return String(Math.floor(value))
}

/** 完整数字：9,133,694,718 */
export function formatCreditsFull(value: number | undefined): string {
  if (value === undefined || value === null) return '--'
  return Math.floor(value).toLocaleString('en-US')
}

/** 三种格式同时返回，用于 tooltip */
export function formatTokenDetail(value: number) {
  return {
    full: formatCreditsFull(value),
    million: (value / 1e6).toFixed(2) + 'M',
    billion: (value / 1e9).toFixed(3) + 'B',
  }
}

/** 兼容旧名 */
export const formatCredits = formatCreditsShort

/** 中文相对时间 */
export function formatRefreshTime(seconds: number): string {
  if (seconds < 60) return `${seconds}秒前更新`
  if (seconds < 3600) return `${Math.floor(seconds / 60)}分钟前更新`
  const d = new Date()
  const h = String(d.getHours()).padStart(2, '0')
  const m = String(d.getMinutes()).padStart(2, '0')
  return `${h}:${m}更新`
}

/** 倒计时 MM:SS */
export function formatCountdown(seconds: number): string {
  const m = Math.floor(seconds / 60)
  const s = seconds % 60
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
}
