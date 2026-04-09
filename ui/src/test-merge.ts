// Test entry point: loads mock Tauri, then bootstraps the app in merge mode
import './test-harness'
import { createApp } from 'vue'
import { createPinia } from 'pinia'
import TestMerge from './views/TestMergeWrapper.vue'
import './style.css'

const app = createApp(TestMerge)
app.use(createPinia())
app.mount('#app')
