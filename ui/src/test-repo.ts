// Test entry point: loads mock Tauri, then bootstraps the app in repo mode
import './test-harness'
import { createApp } from 'vue'
import { createPinia } from 'pinia'
import TestRepoWrapper from './views/TestRepoWrapper.vue'
import './style.css'

const app = createApp(TestRepoWrapper)
app.use(createPinia())
app.mount('#app')
