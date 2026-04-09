// Test harness: mock Tauri invoke for browser-only testing
// This file is imported by test pages to simulate Tauri commands

import type { MergeSummary } from './types/merge'
import type { RepoInfo, RepoPrepResult } from './types/repo'

const mockSummary: MergeSummary = {
  base_file: '/tmp/base.kicad_pcb',
  ours_file: '/tmp/ours.kicad_pcb',
  theirs_file: '/tmp/theirs.kicad_pcb',
  stats: {
    unchanged: 842,
    added_ours: 3,
    added_theirs: 5,
    deleted_ours: 1,
    deleted_theirs: 0,
    modified_ours: 12,
    modified_theirs: 8,
    auto_merged: 29,
    conflicts: 3,
  },
  conflicts: [
    {
      index: 0,
      element_tag: 'footprint',
      label: 'footprint U1 (Microcontroller)',
      identity: 'uuid:fp-u1-uuid',
      kind: 'BothModified',
      base_content: '(footprint "QFP-48"\n\t(at 145.2 98.4)\n\t(property "Value" "STM32G4")\n)',
      ours_content: '(footprint "QFP-48"\n\t(at 145.220 98.400)\n\t(property "Value" "STM32G4")\n)',
      theirs_content: '(footprint "QFP-48"\n\t(at 147.115 102.040)\n\t(property "Value" "STM32G4")\n)',
      resolution: null,
    },
    {
      index: 1,
      element_tag: 'footprint',
      label: 'footprint R5 (Resistor)',
      identity: 'uuid:fp-r5-uuid',
      kind: 'BothModified',
      base_content: '(footprint "R_0402"\n\t(property "Value" "10K")\n)',
      ours_content: '(footprint "R_0402"\n\t(property "Value" "4.7K")\n)',
      theirs_content: '(footprint "R_0402"\n\t(property "Value" "22K")\n)',
      resolution: null,
    },
    {
      index: 2,
      element_tag: 'footprint',
      label: 'footprint C10 (Capacitor)',
      identity: 'uuid:fp-c10-uuid',
      kind: 'ModifyDelete',
      base_content: '(footprint "C_0603"\n\t(property "Value" "100nF")\n)',
      ours_content: '(footprint "C_0603"\n\t(property "Value" "220nF")\n)',
      theirs_content: null,
      resolution: null,
    },
  ],
  changes: [
    { identity: 'uuid:fp-u1-uuid', label: 'footprint U1', element_tag: 'footprint', change_type: 'Conflict' },
    { identity: 'uuid:fp-r5-uuid', label: 'footprint R5', element_tag: 'footprint', change_type: 'Conflict' },
    { identity: 'uuid:fp-c10-uuid', label: 'footprint C10', element_tag: 'footprint', change_type: 'Conflict' },
    { identity: 'uuid:fp-r1-uuid', label: 'footprint R1', element_tag: 'footprint', change_type: 'ModifiedOurs' },
    { identity: 'uuid:fp-r2-uuid', label: 'footprint R2', element_tag: 'footprint', change_type: 'ModifiedTheirs' },
    { identity: 'uuid:seg-3-uuid', label: 'segment (seg-3...)', element_tag: 'segment', change_type: 'AddedOurs' },
    { identity: 'uuid:via-1-uuid', label: 'via (via-1...)', element_tag: 'via', change_type: 'AddedTheirs' },
  ],
  ours_full_content: '(kicad_pcb (version 20241229) (generator "pcbnew"))',
  theirs_full_content: '(kicad_pcb (version 20241229) (generator "pcbnew"))',
  diff_svg: '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 297 210" style="background:#000"><text x="148" y="105" fill="#888" text-anchor="middle" font-size="5">Diff overlay (mock)</text></svg>',
}

const mockRepoInfo: RepoInfo = {
  path: '/home/geoff/projects/ceres/hardware/kicad-astro-daughterboard5.1-geoff3',
  branches: ['main', 'geoff', 'geoff2', 'geoff3', 'geoff4', 'geoff5'],
}

const mockPrepResult: RepoPrepResult = {
  base_oid: '2744f51c',
  ours_rev: 'main',
  theirs_rev: 'geoff',
  files: [
    { path: 'Astro-DB_rev5/Astro-DB_rev5.kicad_pcb', change_type: 'modified' },
    { path: 'Astro-DB_rev5/LED_Drivers.kicad_sch', change_type: 'modified' },
    { path: 'Astro-DB_rev5/uC_Peripherals.kicad_sch', change_type: 'modified' },
    { path: 'Astro-DB_rev5/Power_Misc.kicad_sch', change_type: 'modified' },
    { path: 'Astro-DB_rev5/astro-db-rev5.1.kicad_sym', change_type: 'added' },
    { path: 'Astro-DB_rev5/libraries/footprints/astro-db.pretty/WL-SMCW_0603.kicad_mod', change_type: 'added' },
    { path: 'Astro-DB_rev5/libraries/footprints/astro-db.pretty/R_0402_1005Metric.kicad_mod', change_type: 'added' },
  ],
}

// Mock the Tauri invoke function
;(window as any).__TAURI_INTERNALS__ = {
  invoke: async (cmd: string, args?: any) => {
    console.log(`[mock] invoke ${cmd}`, args)
    switch (cmd) {
      case 'start_merge':
        return mockSummary
      case 'resolve_conflict':
        return null
      case 'save_merge':
        return 'Saved (mock)'
      case 'get_merge_summary':
        return mockSummary
      case 'read_kicad_file':
        return '(kicad_pcb (version 20241229))'
      case 'get_file_type':
        return 'board'
      case 'open_repo':
        return mockRepoInfo
      case 'list_changed_files':
        return mockPrepResult
      case 'start_repo_merge':
        return mockSummary
      default:
        throw new Error(`Unknown command: ${cmd}`)
    }
  },
  convertFileSrc: (path: string) => path,
}

// Mock the dialog plugin — return hardcoded paths
;(window as any).__TAURI_PLUGIN_DIALOG__ = {
  open: async () => '/mock/path/to/repo',
  save: async () => '/mock/output.kicad_pcb',
}
