<script setup lang="ts">
import { useMergeStore } from '../stores/merge'

const store = useMergeStore()

function resolve(resolution: 'ours' | 'theirs') {
  if (store.activeConflict) {
    store.resolveConflict(store.activeConflict.index, resolution)
  }
}
</script>

<template>
  <div class="properties-panel">
    <div class="panel-title">COMPONENT PROPERTIES</div>

    <template v-if="store.activeConflict">
      <div class="component-header">
        REF: {{ store.activeConflict.label }} | {{ store.activeConflict.element_tag.toUpperCase() }}
      </div>

      <div class="props-table">
        <div class="props-header">
          <span class="prop-name">PROPERTY</span>
          <span class="prop-val prop-val--ours">VERSION A</span>
          <span class="prop-val prop-val--theirs">VERSION B</span>
        </div>
      </div>

      <div class="versions">
        <div class="version-block">
          <div class="version-label version-label--base">BASE</div>
          <pre class="version-content">{{ store.activeConflict.base_content ?? '(not present)' }}</pre>
        </div>
        <div class="version-block">
          <div class="version-label version-label--ours">VERSION A</div>
          <pre class="version-content">{{ store.activeConflict.ours_content ?? '(deleted)' }}</pre>
        </div>
        <div class="version-block">
          <div class="version-label version-label--theirs">VERSION B</div>
          <pre class="version-content">{{ store.activeConflict.theirs_content ?? '(deleted)' }}</pre>
        </div>
      </div>

      <div class="intervention-box" v-if="!store.activeConflict.resolution">
        <div class="intervention-title">HUMAN INTERVENTION REQUIRED</div>
        <div class="intervention-desc">
          {{ store.activeConflict.kind === 'BothModified'
            ? 'Both branches modified this element differently.'
            : 'One branch modified this element while the other deleted it.' }}
        </div>
      </div>

      <div class="resolve-buttons">
        <button
          :class="['resolve-btn', 'resolve-btn--ours', { selected: store.activeConflict.resolution === 'ours' }]"
          @click="resolve('ours')"
        >
          ACCEPT A
        </button>
        <button
          :class="['resolve-btn', 'resolve-btn--theirs', { selected: store.activeConflict.resolution === 'theirs' }]"
          @click="resolve('theirs')"
        >
          ACCEPT B
        </button>
      </div>
    </template>

    <div v-else class="no-selection">
      <template v-if="store.conflicts.length === 0">
        All changes auto-merged successfully.
      </template>
      <template v-else>
        Select a conflict from the left panel.
      </template>
    </div>
  </div>
</template>

<style scoped>
.properties-panel {
  width: 300px;
  min-width: 240px;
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
  color: #e5e2e1;
  letter-spacing: 0.1em;
  border-bottom: 1px solid #2a2a2a;
}
.component-header {
  padding: 8px 16px;
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 11px;
  color: #888;
  border-bottom: 1px solid #222;
}
.props-table { padding: 0 16px; }
.props-header {
  display: flex;
  padding: 8px 0;
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.1em;
  text-transform: uppercase;
  border-bottom: 1px solid #2a2a2a;
}
.prop-name { flex: 1; color: #666; }
.prop-val { width: 80px; text-align: right; }
.prop-val--ours { color: #78dc77; }
.prop-val--theirs { color: #ffb5a0; }
.versions { padding: 8px 16px; }
.version-block { margin-bottom: 8px; }
.version-label {
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.05em;
  padding: 4px 8px;
}
.version-label--base { background: #2a2a2a; color: #888; }
.version-label--ours { background: #1a2a1a; color: #78dc77; }
.version-label--theirs { background: #2a1a1a; color: #ffb5a0; }
.version-content {
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 10px;
  line-height: 1.5;
  padding: 8px;
  background: #0e0e0e;
  color: #ccc;
  max-height: 150px;
  overflow: auto;
  white-space: pre-wrap;
  word-break: break-all;
  margin: 0;
}
.intervention-box {
  margin: 8px 16px;
  padding: 10px;
  background: #2a2a1a;
  border-left: 3px solid #dbc90a;
}
.intervention-title {
  font-size: 11px;
  font-weight: 700;
  color: #dbc90a;
  letter-spacing: 0.05em;
  margin-bottom: 4px;
}
.intervention-desc {
  font-size: 11px;
  color: #aaa;
  line-height: 1.4;
}
.resolve-buttons {
  display: flex;
  gap: 8px;
  padding: 12px 16px;
  margin-top: auto;
}
.resolve-btn {
  flex: 1;
  padding: 10px;
  font-family: 'Space Grotesk', system-ui, sans-serif;
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.05em;
  text-transform: uppercase;
  border: 2px solid transparent;
  cursor: pointer;
}
.resolve-btn--ours {
  background: #1a2a1a;
  color: #78dc77;
  border-color: #2a3a2a;
}
.resolve-btn--theirs {
  background: #2a1a1a;
  color: #ffb5a0;
  border-color: #3a2a2a;
}
.resolve-btn:hover { opacity: 0.85; }
.resolve-btn.selected { border-color: #78dc77; }
.resolve-btn--theirs.selected { border-color: #ffb5a0; }
.no-selection {
  padding: 32px 16px;
  text-align: center;
  color: #555;
  font-size: 13px;
}
</style>
