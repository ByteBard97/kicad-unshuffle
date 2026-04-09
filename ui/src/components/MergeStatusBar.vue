<script setup lang="ts">
import { useMergeStore } from '../stores/merge'
import { save } from '@tauri-apps/plugin-dialog'

const store = useMergeStore()

async function saveResult() {
  const path = await save({
    title: 'Save merged KiCad file',
    filters: [
      { name: 'KiCad PCB', extensions: ['kicad_pcb'] },
      { name: 'KiCad Schematic', extensions: ['kicad_sch'] },
    ]
  })
  if (path) {
    try {
      const result = await store.saveMerge(path)
      alert(result)
    } catch (e) {
      alert(`Error: ${e}`)
    }
  }
}
</script>

<template>
  <div class="status-bar">
    <div class="status-left">
      <template v-if="store.conflicts.length > 0">
        <span class="status-icon">&#9888;</span>
        {{ store.unresolvedCount }} of {{ store.conflicts.length }} conflicts remaining
      </template>
      <template v-else>
        <span class="status-icon status-icon--ok">&#10003;</span>
        All changes auto-merged
      </template>
    </div>

    <div class="status-actions">
      <button
        class="nav-btn"
        @click="store.prevConflict"
        :disabled="store.activeConflictIndex <= 0"
      >
        &#8592; Previous
      </button>

      <span class="conflict-counter" v-if="store.conflicts.length > 0">
        {{ store.activeConflictIndex + 1 }} / {{ store.conflicts.length }}
      </span>

      <button
        class="nav-btn"
        @click="store.nextConflict"
        :disabled="store.activeConflictIndex >= store.conflicts.length - 1"
      >
        Next &#8594;
      </button>

      <button
        class="apply-btn"
        :disabled="!store.allResolved"
        @click="saveResult"
      >
        &#10003; Apply
      </button>
    </div>
  </div>
</template>

<style scoped>
.status-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 16px;
  background: #0e0e0e;
  border-top: 1px solid #2a2a2a;
  font-size: 12px;
}
.status-left {
  display: flex;
  align-items: center;
  gap: 6px;
  color: #aaa;
}
.status-icon { color: #dbc90a; }
.status-icon--ok { color: #78dc77; }
.status-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}
.nav-btn {
  padding: 4px 12px;
  font-family: 'Space Grotesk', system-ui, sans-serif;
  font-size: 11px;
  background: #1a1a1a;
  color: #aaa;
  border: 1px solid #2a2a2a;
  cursor: pointer;
}
.nav-btn:disabled { opacity: 0.3; cursor: not-allowed; }
.nav-btn:not(:disabled):hover { background: #2a2a2a; }
.conflict-counter {
  font-weight: 700;
  min-width: 50px;
  text-align: center;
  color: #888;
}
.apply-btn {
  padding: 6px 20px;
  font-family: 'Space Grotesk', system-ui, sans-serif;
  font-size: 12px;
  font-weight: 700;
  letter-spacing: 0.05em;
  text-transform: uppercase;
  background: #78dc77;
  color: #0e0e0e;
  border: none;
  cursor: pointer;
}
.apply-btn:disabled { opacity: 0.3; cursor: not-allowed; }
.apply-btn:not(:disabled):hover { background: #4caf50; }
</style>
