/**
 * 卡片遮罩不透明度曲线（仅作用于 CSS，窗口背景在 1~100% 时保持全透明）
 * gamma > 1：高透明度区间衰减更快，99% 接近全透明但仍与 100% 可区分
 */
const CARD_GAMMA = 1.8

/** 0-99% 卡片不透明度因子（1=完全不透明，0=完全透明） */
export function calcOpaqueFactor(transparency: number): number {
  if (transparency >= 100) return 0
  const remain = 1 - transparency / 100
  return Math.pow(remain, CARD_GAMMA)
}

/** 将透明程度（0=不透明，100=完全透明）应用到页面样式 */
export function applyTransparency(level: number) {
  const transparency = Math.max(0, Math.min(100, Math.round(level)))
  const isFullyTransparent = transparency >= 100
  const factor = calcOpaqueFactor(transparency)

  const cardAlpha = (factor * 0.88).toFixed(4)
  const borderAlpha = (factor * 0.14).toFixed(4)
  const shadowAlpha = (factor * 0.4).toFixed(4)

  document.documentElement.style.setProperty('--transparency', String(transparency))
  document.documentElement.style.setProperty('--bg-opacity', isFullyTransparent ? '0' : factor.toFixed(4))
  document.documentElement.style.setProperty('--card-alpha', cardAlpha)
  document.documentElement.style.setProperty('--border-alpha', borderAlpha)
  document.documentElement.style.setProperty('--shadow-alpha', shadowAlpha)

  const windowTransparent = transparency > 0
  document.documentElement.classList.toggle('is-transparent', windowTransparent)
  document.body.classList.toggle('is-transparent', windowTransparent)
  document.documentElement.classList.toggle('is-fully-transparent', isFullyTransparent)
  document.body.classList.toggle('is-fully-transparent', isFullyTransparent)
}
