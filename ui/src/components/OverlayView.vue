<script setup lang="ts">
import { ref } from 'vue'
import { useMergeStore } from '../stores/merge'

const store = useMergeStore()

// Pan/zoom state
const panX = ref(0)
const panY = ref(0)
const zoom = ref(1)
let isPanning = false
let lastX = 0
let lastY = 0

function onWheel(e: WheelEvent) {
  e.preventDefault()
  const factor = e.deltaY > 0 ? 0.9 : 1.1
  zoom.value = Math.max(0.1, Math.min(20, zoom.value * factor))
}

function onMouseDown(e: MouseEvent) {
  isPanning = true
  lastX = e.clientX
  lastY = e.clientY
}

function onMouseMove(e: MouseEvent) {
  if (!isPanning) return
  panX.value += e.clientX - lastX
  panY.value += e.clientY - lastY
  lastX = e.clientX
  lastY = e.clientY
}

function onMouseUp() {
  isPanning = false
}

function resetView() {
  panX.value = 0
  panY.value = 0
  zoom.value = 1
}

function fitToWindow() {
  panX.value = 0
  panY.value = 0
  zoom.value = 1
}
</script>

<template>
  <div class="overlay-view">
    <div class="overlay-controls">
      <span class="overlay-label overlay-label--a">A (red)</span>
      <span class="overlay-label overlay-label--b">B (cyan)</span>
      <span class="overlay-label">White = identical | Red/Cyan = changed</span>
      <button class="ctrl-btn" @click="resetView">RESET</button>
      <span class="zoom-label">{{ Math.round(zoom * 100) }}%</span>
    </div>
    <div
      v-if="store.summary?.diff_svg"
      class="overlay-canvas"
      @wheel.prevent="onWheel"
      @mousedown="onMouseDown"
      @mousemove="onMouseMove"
      @mouseup="onMouseUp"
      @mouseleave="onMouseUp"
    >
      <div
        class="svg-container"
        :style="{
          transform: `translate(${panX}px, ${panY}px) scale(${zoom})`,
          transformOrigin: '0 0',
        }"
        v-html="store.summary.diff_svg"
      />
    </div>
    <div v-else class="no-svg">
      No diff overlay available.
    </div>
  </div>
</template>

<style scoped>
.overlay-view {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  background: #000;
}
.overlay-controls {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 6px 16px;
  background: #131313;
  border-bottom: 1px solid #2a2a2a;
  flex-shrink: 0;
}
.overlay-label {
  font-size: 11px;
  color: #888;
}
.overlay-label--a { font-weight: 700; color: #ff6666; }
.overlay-label--b { font-weight: 700; color: #66ffff; }
.ctrl-btn {
  padding: 3px 10px;
  font-family: 'Space Grotesk', system-ui, sans-serif;
  font-size: 10px;
  font-weight: 700;
  letter-spacing: 0.05em;
  background: #2a2a2a;
  color: #e5e2e1;
  border: 1px solid #3b3b3b;
  cursor: pointer;
}
.ctrl-btn:hover { background: #353534; }
.zoom-label {
  font-family: 'JetBrains Mono', monospace;
  font-size: 11px;
  color: #555;
  margin-left: auto;
}
.overlay-canvas {
  flex: 1;
  overflow: hidden;
  cursor: grab;
}
.overlay-canvas:active { cursor: grabbing; }
.svg-container {
  will-change: transform;
}
.svg-container :deep(svg) {
  display: block;
  max-width: none;
}
.no-svg {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  color: #555;
}
</style>
