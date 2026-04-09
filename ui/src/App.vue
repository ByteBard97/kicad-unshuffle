<script setup lang="ts">
import { ref } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { invoke } from '@tauri-apps/api/core'
import { useRepoStore } from './stores/repo'
import { useMergeStore } from './stores/merge'
import type { MergeSummary } from './types/merge'
import MergeMode from './views/MergeMode.vue'
import RepoMergeView from './views/RepoMergeView.vue'

const repoStore = useRepoStore()
const mergeStore = useMergeStore()
const mode = ref<'idle' | 'merge' | 'repo'>('idle')

// TEMP: Quick test button — loads the LED_Drivers schematic diff directly
async function quickTest() {
  const repoPath = '/home/geoff/projects/ceres/hardware/kicad-astro-daughterboard5.1-geoff3'
  await repoStore.openRepo(repoPath)
  await invoke('start_repo_merge', {
    repoPath,
    ours: '521fff3724684da6d603046479f3bd21e3958956',
    theirs: '9c0c357d83ab7b8d35f3e52ccd9ffdb9d1d4af4c',
    filePath: 'Astro-DB_rev5/LED_Drivers.kicad_sch',
  })
  const summary = await invoke<MergeSummary>('get_merge_summary')
  mergeStore.summary = summary
  mode.value = 'merge'
}

async function openRepo() {
  const folder = await open({
    title: 'Select KiCad project folder (git repository)',
    directory: true,
  })
  if (!folder) return
  await repoStore.openRepo(folder as string)
  if (repoStore.error) {
    alert(`Not a git repository: ${repoStore.error}`)
    return
  }
  mode.value = 'repo'
}

async function openRecentRepo(path: string) {
  await repoStore.openRepo(path)
  if (repoStore.error) {
    alert(`Could not open: ${repoStore.error}`)
    return
  }
  mode.value = 'repo'
}

function onRepoFileMerge() {
  mode.value = 'merge'
}

function folderName(path: string) {
  return path.split('/').filter(Boolean).pop() || path
}
</script>

<template>
  <div class="app">
    <template v-if="mode === 'idle'">
      <div class="welcome">
        <h1 class="title">KICAD-UNSHUFFLE</h1>
        <p class="tagline">Canonical ordering and merge tools for KiCad files</p>

        <div class="actions">
          <button class="btn btn--primary" @click="openRepo">
            Open Repository
          </button>
          <button class="btn btn--secondary" @click="quickTest" style="background:#2a1a2a;color:#cc88ff;border:1px solid #3a2a3a">
            QUICK TEST (LED_Drivers)
          </button>
        </div>

        <div v-if="repoStore.recentRepos.length" class="recent-repos">
          <div class="recent-header">RECENT REPOSITORIES</div>
          <div
            v-for="path in repoStore.recentRepos"
            :key="path"
            class="recent-item"
            @click="openRecentRepo(path)"
          >
            <span class="recent-name">{{ folderName(path) }}</span>
            <span class="recent-path">{{ path }}</span>
          </div>
        </div>
      </div>
    </template>

    <template v-else-if="mode === 'repo'">
      <div class="toolbar">
        <span class="toolbar-brand">KICAD-UNSHUFFLE</span>
        <button class="btn btn--small" @click="mode = 'idle'">Back</button>
      </div>
      <RepoMergeView @start-file-merge="onRepoFileMerge" />
    </template>

    <template v-else-if="mode === 'merge'">
      <MergeMode @back="mode = 'repo'" />
    </template>
  </div>
</template>

<style>
@import url('https://fonts.googleapis.com/css2?family=Space+Grotesk:wght@400;600;700&display=swap');

* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

html, body, #app, .app {
  height: 100vh;
  width: 100vw;
  overflow: hidden;
  background: #131313;
  color: #e5e2e1;
  font-family: 'Space Grotesk', system-ui, sans-serif;
}

.app {
  display: flex;
  flex-direction: column;
  width: 100%;
  height: 100%;
}

.welcome {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  height: 100%;
  gap: 16px;
}

.title {
  font-size: 36px;
  font-weight: 700;
  color: #78dc77;
  letter-spacing: 0.05em;
}

.tagline {
  color: #666;
  font-size: 14px;
  text-transform: uppercase;
  letter-spacing: 0.05em;
}

.actions {
  margin-top: 24px;
  display: flex;
  gap: 16px;
}

.recent-repos {
  margin-top: 32px;
  width: 100%;
  max-width: 600px;
}

.recent-header {
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.1em;
  color: #666;
  padding-bottom: 8px;
  border-bottom: 1px solid #2a2a2a;
  margin-bottom: 4px;
}

.recent-item {
  padding: 10px 12px;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  gap: 2px;
  border-bottom: 1px solid #1a1a1a;
}

.recent-item:hover {
  background: #1a1a1a;
}

.recent-name {
  font-size: 14px;
  font-weight: 600;
  color: #e5e2e1;
}

.recent-path {
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 11px;
  color: #555;
}

.btn {
  padding: 12px 32px;
  font-family: 'Space Grotesk', system-ui, sans-serif;
  font-size: 14px;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  border: none;
  cursor: pointer;
}

.btn--primary {
  background: #78dc77;
  color: #0e0e0e;
}

.btn--primary:hover {
  background: #4caf50;
}

.btn--small {
  padding: 6px 16px;
  font-size: 12px;
  background: #2a2a2a;
  color: #e5e2e1;
  border: 1px solid #3b3b3b;
}

.btn--small:hover {
  background: #353534;
}

.toolbar {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 8px 16px;
  background: #1a1a1a;
  border-bottom: 1px solid #2a2a2a;
}

.toolbar-brand {
  font-weight: 700;
  font-size: 14px;
  color: #78dc77;
  letter-spacing: 0.05em;
  margin-right: auto;
}
</style>
