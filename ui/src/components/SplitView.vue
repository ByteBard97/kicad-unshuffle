<script setup lang="ts">
import { ref } from 'vue'
import KiCanvasViewer from './KiCanvasViewer.vue'

defineProps<{
  leftContent?: string
  rightContent?: string
  leftLabel?: string
  rightLabel?: string
  fileType?: string
  highlightRef?: string | null
}>()

const leftViewer = ref<InstanceType<typeof KiCanvasViewer> | null>(null)
const rightViewer = ref<InstanceType<typeof KiCanvasViewer> | null>(null)

defineExpose({ leftViewer, rightViewer })
</script>

<template>
  <div class="split-view">
    <div class="split-pane">
      <div class="pane-header pane-header--ours">
        {{ leftLabel || 'OURS (LOCAL)' }}
      </div>
      <KiCanvasViewer
        ref="leftViewer"
        :content="leftContent"
        :file-type="fileType"
        :highlight-ref="highlightRef"
      />
    </div>
    <div class="split-divider" />
    <div class="split-pane">
      <div class="pane-header pane-header--theirs">
        {{ rightLabel || 'B' }}
      </div>
      <KiCanvasViewer
        ref="rightViewer"
        :content="rightContent"
        :file-type="fileType"
        :highlight-ref="highlightRef"
      />
    </div>
  </div>
</template>

<style scoped>
.split-view {
  display: flex;
  width: 100%;
  height: 100%;
}
.split-pane {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.pane-header {
  padding: 6px 16px;
  font-family: 'Space Grotesk', system-ui, sans-serif;
  font-weight: 700;
  font-size: 12px;
  text-transform: uppercase;
  letter-spacing: 0.05em;
}
.pane-header--ours {
  background: #1a1a2a;
  color: #88aaff;
}
.pane-header--theirs {
  background: #2a1a2a;
  color: #cc88ff;
}
.split-divider {
  width: 2px;
  background: #2a2a2a;
}
</style>
