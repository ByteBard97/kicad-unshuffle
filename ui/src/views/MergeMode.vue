<script setup lang="ts">
import { ref, computed, watch } from 'vue'
import { useMergeStore } from '../stores/merge'
import { useRepoStore } from '../stores/repo'
import DiffPanel from '../components/DiffPanel.vue'
import SplitView from '../components/SplitView.vue'
import TextDiffView from '../components/TextDiffView.vue'
import OverlayView from '../components/OverlayView.vue'
import PropertiesPanel from '../components/PropertiesPanel.vue'
import MergeStatusBar from '../components/MergeStatusBar.vue'

defineEmits<{ (e: 'back'): void }>()

const store = useMergeStore()
const repoStore = useRepoStore()

const labelA = computed(() => {
  const rev = repoStore.oursBranch || 'A'
  return rev.length > 12 ? rev.substring(0, 8) : rev
})

const labelB = computed(() => {
  const rev = repoStore.theirsBranch || 'B'
  return rev.length > 12 ? rev.substring(0, 8) : rev
})

const fileType = computed(() => {
  const path = store.summary?.ours_file || store.summary?.theirs_file || ''
  if (path.endsWith('.kicad_pcb')) return 'board'
  if (path.endsWith('.kicad_sch')) return 'schematic'
  const content = store.summary?.ours_full_content || ''
  if (content.trimStart().startsWith('(kicad_pcb')) return 'board'
  return 'schematic'
})

const viewTab = ref<'rendered' | 'overlay' | 'text'>('rendered')

// Watch the store's selected element and extract refdes for KiCanvas
const highlightRef = ref<string | null>(null)

watch(() => store.selectedLabel, (label) => {
  if (!label) { highlightRef.value = null; return }
  console.log('[MergeMode] selectedLabel changed:', label)

  // Extract a KiCanvas-selectable identifier based on element type
  let ref: string | null = null

  if (label.startsWith('symbol ')) {
    // "symbol R50" → "R50", "symbol #PWR0197" → "#PWR0197"
    ref = label.substring(7)
  } else if (label.startsWith('label ')) {
    // "label TX2_GPIO8" → try selecting by label text
    ref = label.substring(6)
  } else if (label.startsWith('hierarchical_label ')) {
    ref = label.substring(19)
  } else {
    // Try refdes pattern as fallback
    const match = label.match(/\b([A-Z#]+\d+)\b/)
    if (match) ref = match[1]
  }

  if (!ref) {
    // Last resort: try UUID
    const uuidMatch = (store.selectedIdentity || '').match(/^uuid:(.+)$/)
    ref = uuidMatch ? uuidMatch[1] : null
  }

  highlightRef.value = ref
  console.log('[MergeMode] highlightRef set to:', ref)
})
</script>

<template>
  <div class="merge-mode">
    <div class="merge-toolbar">
      <span class="toolbar-brand">KICAD-UNSHUFFLE</span>
      <button class="back-btn" @click="$emit('back')">BACK</button>
      <span v-if="highlightRef" class="toolbar-highlight">
        {{ highlightRef }}
      </span>
    </div>
    <div class="merge-body">
      <DiffPanel />
      <div class="merge-center">
        <div class="view-tabs">
          <button :class="['tab', { active: viewTab === 'rendered' }]" @click="viewTab = 'rendered'">
            SIDE BY SIDE
          </button>
          <button :class="['tab', { active: viewTab === 'overlay' }]" @click="viewTab = 'overlay'">
            OVERLAY
          </button>
          <button :class="['tab', { active: viewTab === 'text' }]" @click="viewTab = 'text'">
            TEXT DIFF
          </button>
        </div>
        <div class="view-content">
          <SplitView
            v-show="viewTab === 'rendered'"
            :left-content="store.summary?.ours_full_content"
            :right-content="store.summary?.theirs_full_content"
            :left-label="labelA"
            :right-label="labelB"
            :file-type="fileType"
            :highlight-ref="highlightRef"
          />
          <OverlayView
            v-show="viewTab === 'overlay'"
            :left-content="store.summary?.ours_full_content"
            :right-content="store.summary?.theirs_full_content"
            :file-type="fileType"
            :highlight-ref="highlightRef"
          />
          <TextDiffView v-show="viewTab === 'text'" />
        </div>
      </div>
      <PropertiesPanel />
    </div>
    <MergeStatusBar />
  </div>
</template>

<style scoped>
.merge-mode {
  display: flex;
  flex-direction: column;
  height: 100%;
  width: 100%;
}
.merge-toolbar {
  display: flex;
  align-items: center;
  gap: 24px;
  padding: 8px 16px;
  background: #131313;
  border-bottom: 1px solid #2a2a2a;
}
.toolbar-brand {
  font-weight: 700;
  font-size: 14px;
  color: #78dc77;
  letter-spacing: 0.05em;
}
.back-btn {
  padding: 4px 12px;
  font-family: 'Space Grotesk', system-ui, sans-serif;
  font-size: 11px;
  font-weight: 700;
  background: #2a2a2a;
  color: #e5e2e1;
  border: 1px solid #3b3b3b;
  cursor: pointer;
  letter-spacing: 0.05em;
}
.back-btn:hover { background: #353534; }
.toolbar-tab {
  font-size: 13px;
  color: #666;
  padding: 4px 0;
  cursor: pointer;
}
.toolbar-tab--active {
  color: #e5e2e1;
  border-bottom: 2px solid #78dc77;
}
.toolbar-highlight {
  margin-left: auto;
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 12px;
  color: #dbc90a;
}
.merge-body {
  display: flex;
  flex: 1;
  overflow: hidden;
  width: 100%;
}
.merge-center {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  display: flex;
  flex-direction: column;
}
.view-tabs {
  display: flex;
  gap: 0;
  border-bottom: 1px solid #2a2a2a;
  flex-shrink: 0;
}
.tab {
  padding: 6px 20px;
  font-family: 'Space Grotesk', system-ui, sans-serif;
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  background: none;
  border: none;
  color: #555;
  cursor: pointer;
  border-bottom: 2px solid transparent;
}
.tab:hover { color: #888; }
.tab.active {
  color: #78dc77;
  border-bottom-color: #78dc77;
}
.view-content {
  flex: 1;
  min-height: 0;
  overflow: hidden;
}
</style>
