/**
 * 设置窗口入口
 */
import { createApp } from 'vue'
import { createPinia } from 'pinia'
import ElementPlus from 'element-plus'
import 'element-plus/dist/index.css'
import 'element-plus/theme-chalk/dark/css-vars.css'
import SettingsApp from './SettingsApp.vue'
import { disableContextMenu } from './utils/disableContextMenu'

disableContextMenu()

const app = createApp(SettingsApp)
app.use(createPinia())
app.use(ElementPlus)
app.mount('#app')
