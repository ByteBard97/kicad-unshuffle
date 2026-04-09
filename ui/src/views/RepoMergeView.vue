<script setup lang="ts">
import { ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useRepoStore } from '../stores/repo'
import { useMergeStore } from '../stores/merge'

interface CommitInfo {
  oid: string
  short_oid: string
  message: string
  author: string
  time: number
}

interface FileInfo {
  path: string
  change_type: string
}

const repoStore = useRepoStore()
const mergeStore = useMergeStore()

const emit = defineEmits<{
  (e: 'start-file-merge'): void
}>()

const branchA = ref('')
const branchB = ref('')
const commitsA = ref<CommitInfo[]>([])
const commitsB = ref<CommitInfo[]>([])
const selectedCommitA = ref<string | null>(null)
const selectedCommitB = ref<string | null>(null)
const expandedCommit = ref<string | null>(null)
const commitFilesCache = ref<Record<string, FileInfo[]>>({})
const filterA = ref('')
const filterB = ref('')

function filteredCommits(commits: CommitInfo[], filter: string): CommitInfo[] {
  if (!filter.trim()) return commits
  const q = filter.trim().toLowerCase()
  return commits.filter(c =>
    c.short_oid.toLowerCase().includes(q) ||
    c.oid.toLowerCase().startsWith(q) ||
    c.message.toLowerCase().includes(q) ||
    c.author.toLowerCase().includes(q)
  )
}

watch(branchA, async (val) => {
  if (!val || !repoStore.repoInfo) return
  selectedCommitA.value = null  // Reset commit selection
  commitsA.value = await invoke<CommitInfo[]>('list_commits', {
    repoPath: repoStore.repoInfo.path, branch: val, maxCount: 40
  })
})

watch(branchB, async (val) => {
  if (!val || !repoStore.repoInfo) return
  selectedCommitB.value = null  // Reset commit selection
  commitsB.value = await invoke<CommitInfo[]>('list_commits', {
    repoPath: repoStore.repoInfo.path, branch: val, maxCount: 40
  })
})

async function toggleCommitFiles(oid: string) {
  if (expandedCommit.value === oid) {
    expandedCommit.value = null
    return
  }
  expandedCommit.value = oid
  if (!commitFilesCache.value[oid]) {
    commitFilesCache.value[oid] = await invoke<FileInfo[]>('commit_files', {
      repoPath: repoStore.repoInfo!.path, rev: oid,
    })
  }
}

// Auto-compare when both commits are selected
watch([selectedCommitA, selectedCommitB], async ([a, b]) => {
  if (a && b && a !== b) {
    await repoStore.selectBranches(a, b)
  }
})

async function mergeFile(filePath: string) {
  if (!repoStore.repoInfo || !selectedCommitA.value || !selectedCommitB.value) return
  try {
    await invoke('start_repo_merge', {
      repoPath: repoStore.repoInfo.path,
      ours: selectedCommitA.value,
      theirs: selectedCommitB.value,
      filePath,
    })
    const summary = await invoke<import('../types/merge').MergeSummary>('get_merge_summary')
    mergeStore.summary = summary
    emit('start-file-merge')
  } catch (e) {
    alert(`Merge error: ${e}`)
  }
}

function formatDate(ts: number) {
  const d = new Date(ts * 1000)
  const month = (d.getMonth() + 1).toString().padStart(2, '0')
  const day = d.getDate().toString().padStart(2, '0')
  const hours = d.getHours().toString().padStart(2, '0')
  const mins = d.getMinutes().toString().padStart(2, '0')
  return `${month}/${day} ${hours}:${mins}`
}

function fileIcon(ct: string) {
  if (ct === 'added') return 'A'
  if (ct === 'deleted') return 'D'
  return 'M'
}
</script>

<template>
  <div class="repo-merge">
    <div class="repo-path">{{ repoStore.repoInfo?.path }}</div>

    <!-- Branch selectors -->
    <div class="branch-row">
      <div class="branch-select-group">
        <label class="label">BRANCH A</label>
        <select v-model="branchA" class="select">
          <option value="" disabled>Select branch...</option>
          <option v-for="b in repoStore.branches" :key="b" :value="b">{{ b }}</option>
        </select>
      </div>
      <div class="branch-select-group">
        <label class="label">BRANCH B</label>
        <select v-model="branchB" class="select">
          <option value="" disabled>Select branch...</option>
          <option v-for="b in repoStore.branches" :key="b" :value="b">{{ b }}</option>
        </select>
      </div>
    </div>

    <!-- Side-by-side commit logs -->
    <div class="commit-logs" v-if="commitsA.length || commitsB.length">
      <div class="commit-column">
        <div class="column-header">
          {{ branchA }} — {{ commitsA.length }} commits
          <input
            v-model="filterA"
            class="filter-input"
            placeholder="Filter by hash or message..."
          />
        </div>
        <div
          v-for="c in filteredCommits(commitsA, filterA)" :key="c.oid"
          :class="['commit-row', { selected: selectedCommitA === c.oid }]"
          @click="selectedCommitA = c.oid"
        >
          <div class="commit-main">
            <span class="commit-hash">{{ c.short_oid }}</span>
            <span class="commit-msg">{{ c.message }}</span>
          </div>
          <div class="commit-meta">
            <span class="commit-author">{{ c.author }}</span>
            <span class="commit-time">{{ formatDate(c.time) }}</span>
            <button class="files-btn" @click.stop="toggleCommitFiles(c.oid)" title="Show changed files">
              {{ expandedCommit === c.oid ? '▾' : '▸' }} files
            </button>
          </div>
          <div v-if="expandedCommit === c.oid && commitFilesCache[c.oid]" class="commit-files">
            <div v-for="f in commitFilesCache[c.oid]" :key="f.path" class="commit-file">
              <span :class="['file-icon', `icon--${f.change_type}`]">{{ fileIcon(f.change_type) }}</span>
              <span class="file-name">{{ f.path }}</span>
            </div>
          </div>
        </div>
      </div>

      <div class="column-divider" />

      <div class="commit-column">
        <div class="column-header">
          {{ branchB }} — {{ commitsB.length }} commits
          <input
            v-model="filterB"
            class="filter-input"
            placeholder="Filter by hash or message..."
          />
        </div>
        <div
          v-for="c in filteredCommits(commitsB, filterB)" :key="c.oid"
          :class="['commit-row', { selected: selectedCommitB === c.oid }]"
          @click="selectedCommitB = c.oid"
        >
          <div class="commit-main">
            <span class="commit-hash">{{ c.short_oid }}</span>
            <span class="commit-msg">{{ c.message }}</span>
          </div>
          <div class="commit-meta">
            <span class="commit-author">{{ c.author }}</span>
            <span class="commit-time">{{ formatDate(c.time) }}</span>
            <button class="files-btn" @click.stop="toggleCommitFiles(c.oid)" title="Show changed files">
              {{ expandedCommit === c.oid ? '▾' : '▸' }} files
            </button>
          </div>
          <div v-if="expandedCommit === c.oid && commitFilesCache[c.oid]" class="commit-files">
            <div v-for="f in commitFilesCache[c.oid]" :key="f.path" class="commit-file">
              <span :class="['file-icon', `icon--${f.change_type}`]">{{ fileIcon(f.change_type) }}</span>
              <span class="file-name">{{ f.path }}</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Compare info -->
    <div class="compare-info-bar" v-if="selectedCommitA && selectedCommitB && selectedCommitA !== selectedCommitB">
      Comparing {{ selectedCommitA?.substring(0,8) }} vs {{ selectedCommitB?.substring(0,8) }}
    </div>

    <div v-if="repoStore.loading" class="loading">Analyzing...</div>
    <div v-if="repoStore.error" class="error">{{ repoStore.error }}</div>

    <!-- Changed files list -->
    <div v-if="repoStore.prepResult" class="file-list">
      <div class="file-list-header">
        <span>KICAD FILES CHANGED BETWEEN COMMITS</span>
        <span class="file-count">{{ repoStore.files.length }} files</span>
      </div>
      <div class="file-list-info">
        Common ancestor: {{ repoStore.prepResult.base_oid }}
      </div>
      <div
        v-for="file in repoStore.files"
        :key="file.path"
        class="file-item"
      >
        <span :class="['file-badge', `badge--${file.change_type}`]">
          {{ file.change_type.charAt(0).toUpperCase() }}
        </span>
        <span class="file-path">{{ file.path }}</span>
        <button
          v-if="file.change_type === 'modified'"
          class="btn btn--small btn--view"
          @click="mergeFile(file.path)"
        >
          VIEW
        </button>
        <span v-else class="file-status">{{ file.change_type }}</span>
      </div>
    </div>
  </div>
</template>

<style scoped>
.repo-merge {
  flex: 1;
  display: flex;
  flex-direction: column;
  padding: 24px;
  overflow-y: auto;
  width: 100%;
}
.repo-path {
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 11px;
  color: #555;
  margin-bottom: 16px;
}
.branch-row {
  display: flex;
  gap: 24px;
  margin-bottom: 16px;
}
.branch-select-group {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.label {
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.1em;
  color: #888;
}
.select {
  padding: 8px 12px;
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 13px;
  background: #1a1a1a;
  color: #e5e2e1;
  border: 1px solid #2a2a2a;
  border-bottom: 2px solid #3b3b3b;
}
.select:focus { border-bottom-color: #78dc77; outline: none; }
.select option {
  background: #1a1a1a;
  color: #e5e2e1;
}
.select option:checked {
  background: #2a3a2a;
  color: #78dc77;
}

/* Side-by-side commit logs */
.commit-logs {
  display: flex;
  gap: 0;
  margin-bottom: 16px;
  flex: 1;
  min-height: 0;
  overflow: hidden;
}
.commit-column {
  flex: 1;
  overflow-y: auto;
  background: #151515;
}
.column-divider {
  width: 2px;
  background: #2a2a2a;
}
.column-header {
  position: sticky;
  top: 0;
  z-index: 1;
  padding: 8px 12px;
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.05em;
  color: #78dc77;
  background: #1a1a1a;
  border-bottom: 1px solid #2a2a2a;
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.filter-input {
  width: 100%;
  padding: 5px 8px;
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 13px;
  background: #0e0e0e;
  color: #e5e2e1;
  border: 1px solid #2a2a2a;
  border-bottom: 2px solid #3b3b3b;
}
.filter-input:focus {
  border-bottom-color: #78dc77;
  outline: none;
}
.filter-input::placeholder {
  color: #444;
}
.commit-row {
  padding: 6px 12px;
  cursor: pointer;
  border-left: 3px solid transparent;
  border-bottom: 1px solid #1a1a1a;
}
.commit-row:hover { background: #1c1c1c; }
.commit-row.selected {
  background: #1e2a1e;
  border-left-color: #78dc77;
}
.commit-main {
  display: flex;
  gap: 8px;
  align-items: baseline;
}
.commit-hash {
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 11px;
  color: #dbc90a;
  flex-shrink: 0;
}
.commit-msg {
  font-size: 12px;
  color: #ccc;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.commit-meta {
  display: flex;
  gap: 8px;
  margin-top: 2px;
  font-size: 10px;
  color: #555;
}
.commit-author { }
.commit-time { }
.files-btn {
  background: none;
  border: none;
  color: #666;
  cursor: pointer;
  font-size: 10px;
  font-family: inherit;
  padding: 0 4px;
}
.files-btn:hover { color: #78dc77; }
.commit-files {
  margin-top: 4px;
  padding: 4px 0 4px 16px;
  border-top: 1px solid #222;
}
.commit-file {
  display: flex;
  gap: 6px;
  padding: 1px 0;
  font-size: 10px;
}
.file-icon {
  font-weight: 700;
  width: 12px;
  text-align: center;
}
.icon--added { color: #78dc77; }
.icon--deleted { color: #ffb5a0; }
.icon--modified { color: #dbc90a; }
.file-name {
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  color: #888;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.compare-info-bar {
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 11px;
  color: #555;
  padding: 8px 0;
}
.loading { color: #78dc77; font-size: 13px; padding: 8px 0; }
.error { color: #ffb5a0; font-size: 13px; padding: 8px 0; }

/* Changed files list */
.file-list { flex-shrink: 0; }
.file-list-header {
  display: flex;
  justify-content: space-between;
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.1em;
  color: #888;
  padding: 8px 0;
  border-bottom: 1px solid #2a2a2a;
}
.file-count { color: #78dc77; }
.file-list-info {
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 10px;
  color: #555;
  padding: 4px 0 8px;
}
.file-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 6px 0;
  border-bottom: 1px solid #1a1a1a;
}
.file-item:hover { background: #1a1a1a; }
.file-badge {
  width: 20px; height: 20px;
  display: flex; align-items: center; justify-content: center;
  font-size: 10px; font-weight: 700; flex-shrink: 0;
}
.badge--modified { background: #2a2a1a; color: #dbc90a; }
.badge--added { background: #1a2a1a; color: #78dc77; }
.badge--deleted { background: #2a1a1a; color: #ffb5a0; }
.file-path {
  flex: 1;
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 12px; color: #ccc;
}
.file-status { font-size: 10px; letter-spacing: 0.05em; text-transform: uppercase; color: #555; }
.btn { padding: 8px 20px; font-family: 'Space Grotesk', system-ui, sans-serif; font-size: 12px; font-weight: 700; letter-spacing: 0.05em; text-transform: uppercase; border: none; cursor: pointer; }
.btn--primary { background: #78dc77; color: #0e0e0e; }
.btn--primary:hover { background: #4caf50; }
.btn--primary:disabled { opacity: 0.3; cursor: not-allowed; }
.btn--small { padding: 4px 12px; font-size: 11px; }
.btn--view { padding: 4px 16px; font-size: 10px; background: #2a2a2a; color: #e5e2e1; border: 1px solid #3b3b3b; }
.btn--view:hover { background: #353534; }
</style>
