/**
 * MiMo Floating Monitor 入口文件
 * 初始化 Vue 应用、Pinia 状态管理、Element Plus 组件库
 */
import { createApp } from 'vue'
import { createPinia } from 'pinia'
import ElementPlus from 'element-plus'
import 'element-plus/dist/index.css'
import 'element-plus/theme-chalk/dark/css-vars.css'
import './composables/useWindowAnimation'
import { disableContextMenu } from './utils/disableContextMenu'
import App from './App.vue'

disableContextMenu()

const app = createApp(App)

// 注册 Pinia 状态管理
app.use(createPinia())

// 注册 Element Plus 组件库
app.use(ElementPlus)

// 挂载应用
app.mount('#app')
