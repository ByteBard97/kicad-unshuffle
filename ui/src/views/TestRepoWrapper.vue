<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useRepoStore } from '../stores/repo'
import RepoMergeView from './RepoMergeView.vue'
import MergeMode from './MergeMode.vue'

const repoStore = useRepoStore()
const mode = ref<'repo' | 'merge'>('repo')

onMounted(async () => {
  await repoStore.openRepo('/mock/path/to/repo')
})

function onFileMerge() {
  mode.value = 'merge'
}
</script>

<template>
  <div class="app">
    <div class="toolbar">
      <span class="toolbar-brand">KICAD-UNSHUFFLE</span>
      <button v-if="mode === 'merge'" class="btn btn--small" @click="mode = 'repo'">
        Back to Files
      </button>
    </div>
    <RepoMergeView v-if="mode === 'repo'" @start-file-merge="onFileMerge" />
    <MergeMode v-else-if="mode === 'merge'" />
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
.app { display: flex; flex-direction: column; }
.toolbar {
  display: flex; align-items: center; gap: 12px;
  padding: 8px 16px; background: #1a1a1a; border-bottom: 1px solid #2a2a2a;
}
.toolbar-brand { font-weight: 700; font-size: 14px; color: #78dc77; letter-spacing: 0.05em; margin-right: auto; }
.btn--small { padding: 6px 16px; font-size: 12px; background: #2a2a2a; color: #e5e2e1; border: 1px solid #3b3b3b; cursor: pointer; font-family: inherit; }
</style>
