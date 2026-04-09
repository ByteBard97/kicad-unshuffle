<script setup lang="ts">
import { ref, watch, onMounted } from 'vue'

const props = defineProps<{
  content?: string
  fileName?: string
  fileType?: string
  highlightRef?: string | null   // Reference designator or UUID to highlight
}>()

const containerRef = ref<HTMLElement | null>(null)
const viewerReady = ref(false)

// Expose methods for parent components (viewport sync)
defineExpose({
  getViewer,
  selectElement,
  zoomToSelection,
  syncViewport,
})

watch(() => props.content, () => {
  viewerReady.value = false
  updateViewer()
})

watch(() => props.highlightRef, (val) => {
  console.log('[KiCanvasViewer] highlightRef changed to:', val, 'viewerReady:', viewerReady.value)
  // Always try — the viewer may be ready even if the event didn't fire
  selectElement(val ?? null)
})

onMounted(() => {
  updateViewer()
})

function updateViewer() {
  if (!containerRef.value || !props.content) return

  const contentLen = props.content.length
  const firstLine = props.content.substring(0, 80)

  // KiCanvas determines file type from the filename extension.
  // Always use a name with the correct extension, regardless of what label was passed.
  let name: string
  if (props.fileType === 'board') {
    name = 'file.kicad_pcb'
  } else if (props.fileType === 'schematic') {
    name = 'file.kicad_sch'
  } else if (props.fileName && (props.fileName.endsWith('.kicad_pcb') || props.fileName.endsWith('.kicad_sch'))) {
    name = props.fileName
  } else {
    // Auto-detect from content
    name = props.content.trimStart().startsWith('(kicad_pcb') ? 'file.kicad_pcb' : 'file.kicad_sch'
  }
  console.log(`[KiCanvasViewer] Loading ${name}: ${contentLen} bytes, starts with: ${firstLine}`)

  containerRef.value.innerHTML = ''

  const embed = document.createElement('kicanvas-embed')
  embed.setAttribute('controls', 'basic')
  embed.setAttribute('controlslist', 'nodownload nooverlay')

  const source = document.createElement('kicanvas-source')
  source.setAttribute('name', name)
  source.textContent = props.content

  embed.appendChild(source)
  containerRef.value.appendChild(embed)

  // Wait for KiCanvas to finish loading then apply initial selection
  embed.addEventListener('kicanvas-loaded', () => {
    viewerReady.value = true
    if (props.highlightRef) {
      // Small delay to let rendering settle
      setTimeout(() => selectElement(props.highlightRef!), 200)
    }
  })
}

/** Get the underlying KiCanvas viewer instance by traversing shadow DOM */
function getViewer(): any | null {
  if (!containerRef.value) return null
  const embed = containerRef.value.querySelector('kicanvas-embed') as any
  if (!embed) return null

  // KiCanvas uses shadow DOM: embed → shadowRoot → kc-*-app (has .viewer)
  if (embed.shadowRoot) {
    const appElements = embed.shadowRoot.querySelectorAll('*')
    for (const el of appElements) {
      if ((el as any).viewer) return (el as any).viewer
      // Also check one level deeper shadow root
      if ((el as any).shadowRoot) {
        const innerElements = (el as any).shadowRoot.querySelectorAll('*')
        for (const inner of innerElements) {
          if ((inner as any).viewer) return (inner as any).viewer
        }
      }
    }
  }

  // Fallback: try non-shadow queries
  for (const child of embed.querySelectorAll('*')) {
    if ((child as any).viewer) return (child as any).viewer
  }
  return null
}

/** Select/highlight an element by reference designator or UUID */
function selectElement(refOrUuid: string | null) {
  const viewer = getViewer()
  if (!viewer) {
    console.warn('[KiCanvasViewer] No viewer instance found')
    return
  }

  console.log('[KiCanvasViewer] selectElement:', refOrUuid, 'viewer type:', viewer.constructor?.name)

  try {
    console.log('[KiCanvasViewer] Calling viewer.select with:', refOrUuid)
    viewer.select(refOrUuid)
    if (refOrUuid && viewer.selected) {
      console.log('[KiCanvasViewer] Selected:', viewer.selected, '— zooming')
      viewer.zoom_to_selection()
    } else if (refOrUuid) {
      console.warn('[KiCanvasViewer] select() did not find:', refOrUuid)
    }
    viewer.draw()
  } catch (e) {
    console.warn('KiCanvas select failed:', e)
  }
}

/** Zoom the viewport to the current selection */
function zoomToSelection() {
  const viewer = getViewer()
  if (!viewer) return
  try {
    viewer.zoom_to_selection()
    viewer.draw()
  } catch (e) {
    console.warn('KiCanvas zoom failed:', e)
  }
}

/** Sync this viewer's viewport to match another viewer's camera */
function syncViewport(sourceBbox: any) {
  const viewer = getViewer()
  if (!viewer) return
  try {
    viewer.viewport.camera.bbox = sourceBbox
    viewer.draw()
  } catch (e) {
    console.warn('KiCanvas sync failed:', e)
  }
}
</script>

<template>
  <div ref="containerRef" class="kicanvas-container">
    <div v-if="!content" class="kicanvas-placeholder">
      No file loaded
    </div>
  </div>
</template>

<style scoped>
.kicanvas-container {
  width: 100%;
  height: 100%;
  flex: 1;
  min-height: 0;
  background: #131313;
  position: relative;
}
.kicanvas-container :deep(kicanvas-embed) {
  position: absolute;
  top: 0;
  left: 0;
  width: 100%;
  height: 100%;
}
.kicanvas-placeholder {
  color: #555;
  font-family: 'Space Grotesk', system-ui, sans-serif;
  font-size: 14px;
  text-transform: uppercase;
  letter-spacing: 0.05em;
}
</style>
