<script setup lang="ts">
import { onMounted } from 'vue'
import { useMergeStore } from '../stores/merge'
import MergeMode from './MergeMode.vue'

const store = useMergeStore()

onMounted(async () => {
  // Trigger the mock merge immediately
  await store.startMerge('/tmp/base.kicad_pcb', '/tmp/ours.kicad_pcb', '/tmp/theirs.kicad_pcb')
})
</script>

<template>
  <div class="app">
    <MergeMode v-if="store.summary" />
    <div v-else style="color: #666; padding: 40px; text-align: center;">
      Loading merge data...
    </div>
  </div>
</template>

<style>
@import url('https://fonts.googleapis.com/css2?family=Space+Grotesk:wght@400;600;700&display=swap');

* { margin: 0; padding: 0; box-sizing: border-box; }

html, body, #app, .app {
  height: 100vh;
  background: #131313;
  color: #e5e2e1;
  font-family: 'Space Grotesk', system-ui, sans-serif;
}

.app {
  display: flex;
  flex-direction: column;
}
</style>
