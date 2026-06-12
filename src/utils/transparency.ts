/** 将透明程度（0=不透明，100=完全透明）应用到页面样式 */
export function applyTransparency(level: number) {
  const transparency = Math.max(0, Math.min(100, Math.round(level)))
  const t = transparency / 100
  const opaque = 1 - t

  // 高透明时快速降低不透明度，100% 时卡片/边框/阴影完全消失
  // 毛玻璃由 macOS 原生 NSVisualEffectView 处理，不再使用 CSS backdrop-filter
  const cardAlpha = (opaque * opaque * 0.88).toFixed(3)
  const borderAlpha = (opaque * 0.14).toFixed(3)
  const shadowAlpha = (opaque * opaque * 0.4).toFixed(3)

  document.documentElement.style.setProperty('--transparency', String(transparency))
  document.documentElement.style.setProperty('--bg-opacity', String(opaque))
  document.documentElement.style.setProperty('--card-alpha', cardAlpha)
  document.documentElement.style.setProperty('--border-alpha', borderAlpha)
  document.documentElement.style.setProperty('--shadow-alpha', shadowAlpha)

  const windowTransparent = transparency > 0
  document.documentElement.classList.toggle('is-transparent', windowTransparent)
  document.body.classList.toggle('is-transparent', windowTransparent)
}
