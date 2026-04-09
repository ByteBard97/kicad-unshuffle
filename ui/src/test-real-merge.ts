// Test entry point: loads REAL schematic files and shows merge view
import type { MergeSummary } from './types/merge'

// Mock Tauri invoke — loads real files from public/ directory
;(window as any).__TAURI_INTERNALS__ = {
  invoke: async (cmd: string, args?: any) => {
    console.log(`[mock] invoke ${cmd}`, args)
    switch (cmd) {
      case 'start_merge':
      case 'start_repo_merge':
      case 'get_merge_summary':
        return mockSummary
      case 'resolve_conflict':
        return null
      case 'save_merge':
        return 'Saved (mock)'
      case 'read_kicad_file':
        return '(kicad_sch (version 20250114))'
      case 'get_file_type':
        return 'schematic'
      default:
        throw new Error(`Unknown command: ${cmd}`)
    }
  },
  convertFileSrc: (path: string) => path,
}

// Load real schematic content
async function loadFiles() {
  const [oursResp, theirsResp] = await Promise.all([
    fetch('/test-ours.kicad_sch'),
    fetch('/test-theirs.kicad_sch'),
  ])
  const oursContent = await oursResp.text()
  const theirsContent = await theirsResp.text()

  mockSummary.ours_full_content = oursContent
  mockSummary.theirs_full_content = theirsContent

  console.log(`[test] Loaded ours: ${oursContent.length} bytes, theirs: ${theirsContent.length} bytes`)

  // Now boot the app with a wrapper that sets the store before rendering
  const { createApp, defineComponent, h, onMounted } = await import('vue')
  const { createPinia } = await import('pinia')
  const { useMergeStore } = await import('./stores/merge')
  const MergeMode = (await import('./views/MergeMode.vue')).default
  await import('./style.css')

  const pinia = createPinia()

  const Wrapper = defineComponent({
    setup() {
      const mergeStore = useMergeStore()
      mergeStore.summary = mockSummary
      return () => h(MergeMode)
    }
  })

  const app = createApp(Wrapper)
  app.use(pinia)
  app.mount('#app')
}

// Build mock summary with real content (will be filled by loadFiles)
const mockSummary: MergeSummary = {
  base_file: 'LED_Drivers.kicad_sch',
  ours_file: '521fff37',
  theirs_file: '9c0c357d',
  stats: {
    unchanged: 6,
    added_ours: 0,
    added_theirs: 39,
    deleted_ours: 0,
    deleted_theirs: 0,
    modified_ours: 0,
    modified_theirs: 105,
    auto_merged: 144,
    conflicts: 0,
  },
  conflicts: [],
  changes: [
    // Symbols with reference designators — these should be selectable in KiCanvas
    { identity: 'uuid:sym-r50', label: 'symbol R50', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:sym-r43', label: 'symbol R43', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:sym-q9', label: 'symbol Q9', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:sym-q8', label: 'symbol Q8', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:sym-q10', label: 'symbol Q10', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:sym-r18', label: 'symbol R18', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:sym-r20', label: 'symbol R20', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:sym-r22', label: 'symbol R22', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:sym-r31', label: 'symbol R31', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:sym-r42', label: 'symbol R42', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:sym-r44', label: 'symbol R44', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:sym-r49', label: 'symbol R49', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:sym-r51', label: 'symbol R51', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:sym-j3', label: 'symbol J3', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:sym-j4', label: 'symbol J4', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    // Labels
    { identity: 'uuid:lbl-1', label: 'label TX2_GPIO8', element_tag: 'label', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:lbl-2', label: 'label TX2_GPIO9', element_tag: 'label', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:lbl-3', label: 'label Red_LED_ind0', element_tag: 'label', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:lbl-4', label: 'label Red_LED_ind1', element_tag: 'label', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:lbl-5', label: 'label Amber_LED_ind0', element_tag: 'label', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:lbl-6', label: 'label Amber_LED_ind1', element_tag: 'label', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:hlbl-1', label: 'hierarchical_label AMBER_LED_EN', element_tag: 'hierarchical_label', change_type: 'ModifiedTheirs' },
    // Power symbols
    { identity: 'uuid:pwr-195', label: 'symbol #PWR0195', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:pwr-196', label: 'symbol #PWR0196', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:pwr-197', label: 'symbol #PWR0197', element_tag: 'symbol', change_type: 'ModifiedTheirs' },
    // Some wires (won't be selectable by refdes, but should still appear in list)
    { identity: 'uuid:wire-1', label: 'wire (00d43a61...)', element_tag: 'wire', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:wire-2', label: 'wire (06fae8a0...)', element_tag: 'wire', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:wire-3', label: 'wire (0c00b080...)', element_tag: 'wire', change_type: 'ModifiedTheirs' },
  ],
  ours_full_content: '', // filled by loadFiles
  theirs_full_content: '', // filled by loadFiles
}

loadFiles()
