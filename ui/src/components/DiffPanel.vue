<script setup lang="ts">
import { computed } from 'vue'
import { useMergeStore } from '../stores/merge'

const store = useMergeStore()

const groupedChanges = computed(() => {
  if (!store.summary) return { modified: [], added: [], deleted: [], conflict: [] }
  const changes = store.summary.changes || []
  return {
    modified: changes.filter(c => c.change_type === 'ModifiedOurs' || c.change_type === 'ModifiedTheirs'),
    added: changes.filter(c => c.change_type === 'AddedOurs' || c.change_type === 'AddedTheirs'),
    deleted: changes.filter(c => c.change_type === 'DeletedOurs' || c.change_type === 'DeletedTheirs'),
    conflict: changes.filter(c => c.change_type === 'Conflict'),
  }
})

function changeSide(ct: string) {
  if (ct.endsWith('Ours')) return 'A'
  if (ct.endsWith('Theirs')) return 'B'
  return ''
}

function selectItem(identity: string, label: string) {
  store.selectElement(identity, label)
}
</script>

<template>
  <div class="diff-panel">
    <div class="panel-title">DIFFERENCES</div>

    <!-- Conflicts -->
    <div class="section" v-if="groupedChanges.conflict.length">
      <div class="section-header section-header--conflict">
        CONFLICTS ({{ groupedChanges.conflict.length }})
      </div>
      <div
        v-for="c in groupedChanges.conflict" :key="c.identity"
        :class="['item', { active: store.selectedIdentity === c.identity }]"
        @click="selectItem(c.identity, c.label)"
      >
        <span class="item-icon icon--conflict">!</span>
        <span class="item-label">{{ c.label }}</span>
      </div>
    </div>

    <!-- Modified -->
    <div class="section" v-if="groupedChanges.modified.length">
      <div class="section-header section-header--modified">
        MODIFIED ({{ groupedChanges.modified.length }})
      </div>
      <div
        v-for="c in groupedChanges.modified" :key="c.identity"
        :class="['item', { active: store.selectedIdentity === c.identity }]"
        @click="selectItem(c.identity, c.label)"
      >
        <span class="item-icon icon--modified">M</span>
        <span class="item-label">{{ c.label }}</span>
        <span class="item-side">{{ changeSide(c.change_type) }}</span>
      </div>
    </div>

    <!-- Added -->
    <div class="section" v-if="groupedChanges.added.length">
      <div class="section-header section-header--added">
        ADDED ({{ groupedChanges.added.length }})
      </div>
      <div
        v-for="c in groupedChanges.added" :key="c.identity"
        :class="['item', { active: store.selectedIdentity === c.identity }]"
        @click="selectItem(c.identity, c.label)"
      >
        <span class="item-icon icon--added">A</span>
        <span class="item-label">{{ c.label }}</span>
        <span class="item-side">{{ changeSide(c.change_type) }}</span>
      </div>
    </div>

    <!-- Deleted -->
    <div class="section" v-if="groupedChanges.deleted.length">
      <div class="section-header section-header--deleted">
        DELETED ({{ groupedChanges.deleted.length }})
      </div>
      <div
        v-for="c in groupedChanges.deleted" :key="c.identity"
        :class="['item', { active: store.selectedIdentity === c.identity }]"
        @click="selectItem(c.identity, c.label)"
      >
        <span class="item-icon icon--deleted">D</span>
        <span class="item-label">{{ c.label }}</span>
        <span class="item-side">{{ changeSide(c.change_type) }}</span>
      </div>
    </div>

    <div v-if="!store.summary?.changes?.length" class="empty">
      No element-level changes detected.
    </div>
  </div>
</template>

<style scoped>
.diff-panel {
  width: 280px;
  min-width: 220px;
  background: #1a1a1a;
  overflow-y: auto;
  font-size: 12px;
  display: flex;
  flex-direction: column;
}
.panel-title {
  padding: 10px 16px;
  font-weight: 700;
  font-size: 11px;
  color: #78dc77;
  letter-spacing: 0.1em;
  border-bottom: 1px solid #2a2a2a;
}
.section-header {
  padding: 6px 16px;
  font-weight: 600;
  font-size: 10px;
  letter-spacing: 0.05em;
  text-transform: uppercase;
  position: sticky;
  top: 0;
  z-index: 1;
}
.section-header--conflict { color: #dbc90a; background: #2a2a1a; }
.section-header--modified { color: #dbc90a; background: #22221a; }
.section-header--added { color: #78dc77; background: #1a221a; }
.section-header--deleted { color: #ffb5a0; background: #221a1a; }
.item {
  padding: 5px 16px;
  cursor: pointer;
  display: flex;
  align-items: center;
  gap: 8px;
  border-left: 3px solid transparent;
}
.item:hover { background: #222; }
.item.active {
  background: #252525;
  border-left-color: #78dc77;
}
.item-icon {
  font-weight: 700;
  font-size: 10px;
  width: 16px;
  height: 16px;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}
.icon--conflict { background: #2a2a1a; color: #dbc90a; }
.icon--modified { background: #2a2a1a; color: #dbc90a; }
.icon--added { background: #1a2a1a; color: #78dc77; }
.icon--deleted { background: #2a1a1a; color: #ffb5a0; }
.item-label {
  flex: 1;
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 11px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.item-side {
  font-size: 9px;
  font-weight: 700;
  color: #555;
  letter-spacing: 0.05em;
}
.empty {
  padding: 24px 16px;
  color: #555;
  text-align: center;
}
</style>
