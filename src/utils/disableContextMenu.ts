/** 禁止 WebView 默认右键菜单（刷新、另存为、打印等） */
export function disableContextMenu() {
  document.addEventListener(
    'contextmenu',
    (event) => {
      event.preventDefault()
    },
    { capture: true },
  )
}
