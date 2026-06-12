import { nextTick, onUnmounted, type Ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'

const SHOW_OPTS: KeyframeAnimationOptions = {
  duration: 300,
  easing: 'cubic-bezier(0.22, 1.12, 0.36, 1)',
  fill: 'forwards',
}

const HIDE_OPTS: KeyframeAnimationOptions = {
  duration: 240,
  easing: 'cubic-bezier(0.4, 0, 0.75, 0.2)',
  fill: 'forwards',
}

let shellRef: Ref<HTMLElement | null> | null = null
let animating = false

function prefersReducedMotion() {
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches
}

function resetShellStyles(el: HTMLElement) {
  el.style.transform = ''
  el.style.opacity = ''
}

function getShell(): HTMLElement | null {
  return shellRef?.value ?? null
}

/** 确保窗口内容可见（动画失败或未执行时的兜底） */
export function ensureWindowVisible() {
  const el = getShell()
  if (el) resetShellStyles(el)
}

async function playShowAnimation() {
  if (animating) return
  const el = getShell()

  animating = true
  try {
    if (!el || prefersReducedMotion()) {
      ensureWindowVisible()
      return
    }

    el.getAnimations().forEach((a) => a.cancel())
    el.style.transform = 'scale(0.88)'
    el.style.opacity = '0'

    await nextTick()
    await new Promise<void>((resolve) => {
      requestAnimationFrame(() => requestAnimationFrame(() => resolve()))
    })

    await el.animate(
      [
        { transform: 'scale(0.88)', opacity: 0 },
        { transform: 'scale(1)', opacity: 1 },
      ],
      SHOW_OPTS,
    ).finished
  } catch {
    // 动画被取消或失败时忽略
  } finally {
    ensureWindowVisible()
    animating = false
  }
}

async function playHideAnimation() {
  if (animating) return
  const el = getShell()

  animating = true
  try {
    if (!el || prefersReducedMotion()) {
      ensureWindowVisible()
      await invoke('hide_window')
      return
    }

    el.getAnimations().forEach((a) => a.cancel())
    resetShellStyles(el)

    await el.animate(
      [
        { transform: 'scale(1)', opacity: 1 },
        { transform: 'scale(0.88)', opacity: 0 },
      ],
      HIDE_OPTS,
    ).finished

    await invoke('hide_window')
  } catch {
    await invoke('hide_window').catch(() => {})
  } finally {
    ensureWindowVisible()
    animating = false
  }
}

/** 注册全局动画入口，供 Rust eval 在窗口显示/隐藏时直接调用 */
function registerWindowAnimationHandlers() {
  window.__mimoAnimateShow = () => playShowAnimation()
  window.__mimoAnimateHide = () => playHideAnimation()
}

export function useWindowAnimation(ref: Ref<HTMLElement | null>) {
  shellRef = ref
  registerWindowAnimationHandlers()

  onUnmounted(() => {
    delete window.__mimoAnimateShow
    delete window.__mimoAnimateHide
    if (shellRef === ref) shellRef = null
  })
}

// 模块加载时即注册，避免托盘点击早于 Vue onMounted
registerWindowAnimationHandlers()
