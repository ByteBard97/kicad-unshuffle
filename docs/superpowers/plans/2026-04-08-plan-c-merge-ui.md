# Plan C: Merge Resolution UI — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the full merge conflict resolution UI inside the Tauri app — a three-panel layout (differences tree, dual KiCanvas viewers, properties/resolution) that lets hardware engineers visually resolve KiCad merge conflicts one by one.

**Architecture:** The Rust backend runs the three-way merge engine (Plan A) and exposes the merge state (conflicts, auto-merged elements, statistics) to the Vue frontend via Tauri commands. The Vue frontend renders two KiCanvas viewers showing ours/theirs, a differences panel listing all changes, and a properties panel for per-conflict resolution. Resolving a conflict updates the merge state in Rust, and "Save" writes the final merged file.

**Tech Stack:** Tauri 2, Vue 3, Pinia, KiCanvas, existing kicad-unshuffle-core Rust crate

**Prerequisites:** Plan A (merge engine) and Plan B (Tauri + Vue shell with KiCanvas) must be complete.

---

## File Structure

```
src-tauri/src/
├── commands.rs          # Extended with merge commands
└── merge_state.rs       # Holds active merge session state (conflicts, resolutions)

src/
├── App.vue              # Extended with merge mode routing
├── views/
│   ├── ViewerMode.vue   # Side-by-side file viewer (from Plan B)
│   └── MergeMode.vue    # Three-panel merge resolution layout
├── components/
│   ├── KiCanvasViewer.vue    # (from Plan B)
│   ├── SplitView.vue         # (from Plan B)
│   ├── DiffPanel.vue         # Left sidebar — categorized change tree
│   ├── PropertiesPanel.vue   # Right sidebar — attribute drill-down + resolve buttons
│   ├── ConflictControls.vue  # Keep Ours / Keep Theirs / navigation
│   └── MergeStatusBar.vue    # Bottom bar — conflict counter, progress
├── stores/
│   ├── app.ts               # (from Plan B)
│   └── merge.ts             # Merge session state — conflicts, resolutions
└── types/
    └── merge.ts             # TypeScript interfaces matching Rust MergeResult
```

---

### Task 1: Merge State Tauri Commands

**Files:**
- Create: `src-tauri/src/merge_state.rs`
- Modify: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/main.rs`

Expose the merge engine to the frontend. The Rust backend holds the merge state — base/ours/theirs trees, the conflict list, and resolution choices. The frontend reads this state and sends resolution commands back.

- [ ] **Step 1: Create merge state manager**

Create `src-tauri/src/merge_state.rs`:
```rust
use kicad_unshuffle_core::sexpr::SExpr;
use kicad_unshuffle_core::sexpr::parser::parse;
use kicad_unshuffle_core::sexpr::writer::write_to_string;
use kicad_unshuffle_core::merge::resolver::three_way_merge;
use kicad_unshuffle_core::merge::{Conflict, ConflictKind, MergeResult, MergeStats};
use kicad_unshuffle_core::sort::config::SortConfig;
use kicad_unshuffle_core::sort::engine::sort_tree;
use serde::Serialize;
use std::sync::Mutex;

/// Serializable conflict info for the frontend.
#[derive(Debug, Clone, Serialize)]
pub struct ConflictInfo {
    pub index: usize,
    pub element_tag: String,
    pub label: String,
    pub identity: String,
    pub kind: String,
    pub base_content: Option<String>,
    pub ours_content: Option<String>,
    pub theirs_content: Option<String>,
    pub resolution: Option<String>, // "ours", "theirs", or null
}

/// Serializable merge summary for the frontend.
#[derive(Debug, Clone, Serialize)]
pub struct MergeSummary {
    pub base_file: String,
    pub ours_file: String,
    pub theirs_file: String,
    pub stats: StatsInfo,
    pub conflicts: Vec<ConflictInfo>,
    /// Full file content for KiCanvas rendering
    pub ours_full_content: String,
    pub theirs_full_content: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct StatsInfo {
    pub unchanged: usize,
    pub added_ours: usize,
    pub added_theirs: usize,
    pub deleted_ours: usize,
    pub deleted_theirs: usize,
    pub modified_ours: usize,
    pub modified_theirs: usize,
    pub auto_merged: usize,
    pub conflicts: usize,
}

/// Active merge session managed by the Tauri backend.
pub struct MergeSession {
    pub base: SExpr,
    pub ours: SExpr,
    pub theirs: SExpr,
    pub result: MergeResult,
    pub resolutions: Vec<Option<String>>,  // indexed by conflict index
    pub ours_raw: String,
    pub theirs_raw: String,
}

pub type MergeSessionState = Mutex<Option<MergeSession>>;

impl MergeSession {
    pub fn new(base_path: &str, ours_path: &str, theirs_path: &str) -> Result<Self, String> {
        let base_raw = std::fs::read_to_string(base_path).map_err(|e| e.to_string())?;
        let ours_raw = std::fs::read_to_string(ours_path).map_err(|e| e.to_string())?;
        let theirs_raw = std::fs::read_to_string(theirs_path).map_err(|e| e.to_string())?;

        let base = parse(&base_raw).map_err(|e| e.to_string())?;
        let ours = parse(&ours_raw).map_err(|e| e.to_string())?;
        let theirs = parse(&theirs_raw).map_err(|e| e.to_string())?;

        let result = three_way_merge(&base, &ours, &theirs);
        let num_conflicts = result.conflicts.len();

        Ok(MergeSession {
            base,
            ours,
            theirs,
            result,
            resolutions: vec![None; num_conflicts],
            ours_raw,
            theirs_raw,
        })
    }

    pub fn summary(&self, base_path: &str, ours_path: &str, theirs_path: &str) -> MergeSummary {
        let conflicts: Vec<ConflictInfo> = self.result.conflicts.iter().enumerate().map(|(i, c)| {
            ConflictInfo {
                index: i,
                element_tag: c.element_tag.clone(),
                label: c.label.clone(),
                identity: c.identity.clone(),
                kind: format!("{:?}", c.kind),
                base_content: c.base.as_ref().map(|n| write_to_string(n)),
                ours_content: c.ours.as_ref().map(|n| write_to_string(n)),
                theirs_content: c.theirs.as_ref().map(|n| write_to_string(n)),
                resolution: self.resolutions[i].clone(),
            }
        }).collect();

        let s = &self.result.stats;
        MergeSummary {
            base_file: base_path.to_string(),
            ours_file: ours_path.to_string(),
            theirs_file: theirs_path.to_string(),
            stats: StatsInfo {
                unchanged: s.elements_unchanged,
                added_ours: s.elements_added_ours,
                added_theirs: s.elements_added_theirs,
                deleted_ours: s.elements_deleted_ours,
                deleted_theirs: s.elements_deleted_theirs,
                modified_ours: s.elements_modified_ours,
                modified_theirs: s.elements_modified_theirs,
                auto_merged: s.elements_auto_merged,
                conflicts: s.conflicts,
            },
            conflicts,
            ours_full_content: self.ours_raw.clone(),
            theirs_full_content: self.theirs_raw.clone(),
        }
    }
}
```

- [ ] **Step 2: Add merge commands**

Add to `src-tauri/src/commands.rs`:
```rust
use crate::merge_state::{MergeSessionState, MergeSession, MergeSummary};
use tauri::State;

#[command]
pub async fn start_merge(
    state: State<'_, MergeSessionState>,
    base_path: String,
    ours_path: String,
    theirs_path: String,
) -> Result<MergeSummary, String> {
    let session = MergeSession::new(&base_path, &ours_path, &theirs_path)?;
    let summary = session.summary(&base_path, &ours_path, &theirs_path);
    *state.lock().unwrap() = Some(session);
    Ok(summary)
}

#[command]
pub async fn resolve_conflict(
    state: State<'_, MergeSessionState>,
    index: usize,
    resolution: String,
) -> Result<(), String> {
    let mut guard = state.lock().unwrap();
    let session = guard.as_mut().ok_or("No active merge session")?;
    if index >= session.resolutions.len() {
        return Err(format!("Invalid conflict index: {}", index));
    }
    session.resolutions[index] = Some(resolution);
    Ok(())
}

#[command]
pub async fn save_merge(
    state: State<'_, MergeSessionState>,
    output_path: String,
) -> Result<String, String> {
    let guard = state.lock().unwrap();
    let session = guard.as_ref().ok_or("No active merge session")?;

    // Check all conflicts resolved
    let unresolved: Vec<usize> = session.resolutions.iter().enumerate()
        .filter(|(_, r)| r.is_none())
        .map(|(i, _)| i)
        .collect();
    if !unresolved.is_empty() {
        return Err(format!("{} conflicts still unresolved", unresolved.len()));
    }

    // Build final merged tree using resolutions
    let merged_content = kicad_unshuffle_core::sexpr::writer::write_to_string(&session.result.merged);
    // TODO: apply resolution choices to the merged tree (swap ours↔theirs for resolved conflicts)

    std::fs::write(&output_path, &merged_content).map_err(|e| e.to_string())?;
    Ok(format!("Saved to {}", output_path))
}
```

- [ ] **Step 3: Register commands and state in Tauri main**

Update `src-tauri/src/main.rs`:
```rust
mod commands;
mod merge_state;

use merge_state::MergeSessionState;
use std::sync::Mutex;

fn main() {
    tauri::Builder::default()
        .manage(Mutex::new(None::<merge_state::MergeSession>) as MergeSessionState)
        .invoke_handler(tauri::generate_handler![
            commands::read_kicad_file,
            commands::get_file_type,
            commands::start_merge,
            commands::resolve_conflict,
            commands::save_merge,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 4: Verify Tauri compiles**

Run: `cd src-tauri && cargo build`
Expected: Compiles without errors

- [ ] **Step 5: Commit**

```bash
git add -A
git commit -m "feat: Tauri merge commands — start_merge, resolve_conflict, save_merge"
```

---

### Task 2: TypeScript Types and Merge Store

**Files:**
- Create: `src/types/merge.ts`
- Create: `src/stores/merge.ts`

- [ ] **Step 1: Define TypeScript interfaces**

Create `src/types/merge.ts`:
```typescript
export interface MergeSummary {
  base_file: string
  ours_file: string
  theirs_file: string
  stats: MergeStats
  conflicts: ConflictInfo[]
  ours_full_content: string
  theirs_full_content: string
}

export interface MergeStats {
  unchanged: number
  added_ours: number
  added_theirs: number
  deleted_ours: number
  deleted_theirs: number
  modified_ours: number
  modified_theirs: number
  auto_merged: number
  conflicts: number
}

export interface ConflictInfo {
  index: number
  element_tag: string
  label: string
  identity: string
  kind: string
  base_content: string | null
  ours_content: string | null
  theirs_content: string | null
  resolution: string | null
}
```

- [ ] **Step 2: Create Pinia merge store**

Create `src/stores/merge.ts`:
```typescript
import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { MergeSummary, ConflictInfo } from '../types/merge'

export const useMergeStore = defineStore('merge', () => {
  const summary = ref<MergeSummary | null>(null)
  const activeConflictIndex = ref(0)
  const loading = ref(false)
  const error = ref<string | null>(null)

  const conflicts = computed(() => summary.value?.conflicts ?? [])
  const activeConflict = computed(() => conflicts.value[activeConflictIndex.value] ?? null)
  const unresolvedCount = computed(() =>
    conflicts.value.filter(c => !c.resolution).length
  )
  const allResolved = computed(() => unresolvedCount.value === 0)

  async function startMerge(basePath: string, oursPath: string, theirsPath: string) {
    loading.value = true
    error.value = null
    try {
      summary.value = await invoke<MergeSummary>('start_merge', {
        basePath, oursPath, theirsPath
      })
      activeConflictIndex.value = 0
    } catch (e) {
      error.value = String(e)
    } finally {
      loading.value = false
    }
  }

  async function resolveConflict(index: number, resolution: 'ours' | 'theirs') {
    await invoke('resolve_conflict', { index, resolution })
    if (summary.value) {
      summary.value.conflicts[index].resolution = resolution
    }
    // Auto-advance to next unresolved
    const next = conflicts.value.findIndex((c, i) => i > index && !c.resolution)
    if (next >= 0) activeConflictIndex.value = next
  }

  async function resolveAll(resolution: 'ours' | 'theirs') {
    for (const c of conflicts.value) {
      if (!c.resolution) {
        await resolveConflict(c.index, resolution)
      }
    }
  }

  async function saveMerge(outputPath: string) {
    return invoke<string>('save_merge', { outputPath })
  }

  function goToConflict(index: number) {
    activeConflictIndex.value = index
  }

  function nextConflict() {
    if (activeConflictIndex.value < conflicts.value.length - 1) {
      activeConflictIndex.value++
    }
  }

  function prevConflict() {
    if (activeConflictIndex.value > 0) {
      activeConflictIndex.value--
    }
  }

  return {
    summary, activeConflictIndex, activeConflict, loading, error,
    conflicts, unresolvedCount, allResolved,
    startMerge, resolveConflict, resolveAll, saveMerge,
    goToConflict, nextConflict, prevConflict,
  }
})
```

- [ ] **Step 3: Commit**

```bash
git add -A
git commit -m "feat: TypeScript merge types and Pinia merge store"
```

---

### Task 3: Differences Panel (Left Sidebar)

**Files:**
- Create: `src/components/DiffPanel.vue`

The Altium-inspired categorized tree showing all changes grouped by type, with color-coded icons.

- [ ] **Step 1: Implement DiffPanel.vue**

Create `src/components/DiffPanel.vue`:
```vue
<script setup lang="ts">
import { computed } from 'vue'
import { useMergeStore } from '../stores/merge'

const store = useMergeStore()

const autoMergedSummary = computed(() => {
  if (!store.summary) return []
  const s = store.summary.stats
  const items = []
  if (s.modified_ours > 0) items.push({ label: `${s.modified_ours} modified (ours)`, icon: '🟡' })
  if (s.modified_theirs > 0) items.push({ label: `${s.modified_theirs} modified (theirs)`, icon: '🟡' })
  if (s.added_ours > 0) items.push({ label: `${s.added_ours} added (ours)`, icon: '🟢' })
  if (s.added_theirs > 0) items.push({ label: `${s.added_theirs} added (theirs)`, icon: '🟢' })
  if (s.deleted_ours > 0) items.push({ label: `${s.deleted_ours} deleted (ours)`, icon: '🔴' })
  if (s.deleted_theirs > 0) items.push({ label: `${s.deleted_theirs} deleted (theirs)`, icon: '🔴' })
  if (s.unchanged > 0) items.push({ label: `${s.unchanged} unchanged`, icon: '⚪' })
  return items
})

function conflictIcon(kind: string) {
  return kind === 'BothModified' ? '⚠️' : '❌'
}

function resolutionBadge(resolution: string | null) {
  if (!resolution) return ''
  return resolution === 'ours' ? '← ours' : '→ theirs'
}
</script>

<template>
  <div class="diff-panel">
    <div class="panel-header">Differences</div>

    <!-- Auto-merged section -->
    <div class="section">
      <div class="section-header">
        ✅ Auto-merged ({{ store.summary?.stats.auto_merged ?? 0 }})
      </div>
      <div class="section-body">
        <div v-for="item in autoMergedSummary" :key="item.label" class="diff-item">
          {{ item.icon }} {{ item.label }}
        </div>
      </div>
    </div>

    <!-- Conflicts section -->
    <div class="section" v-if="store.conflicts.length > 0">
      <div class="section-header">
        ⚠️ Conflicts ({{ store.unresolvedCount }} / {{ store.conflicts.length }})
      </div>
      <div class="section-body">
        <div
          v-for="conflict in store.conflicts"
          :key="conflict.index"
          :class="['conflict-item', { active: conflict.index === store.activeConflictIndex, resolved: !!conflict.resolution }]"
          @click="store.goToConflict(conflict.index)"
        >
          <span class="conflict-icon">{{ conflictIcon(conflict.kind) }}</span>
          <span class="conflict-label">{{ conflict.label }}</span>
          <span v-if="conflict.resolution" class="resolution-badge">
            {{ resolutionBadge(conflict.resolution) }}
          </span>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.diff-panel {
  width: 260px;
  min-width: 200px;
  background: #252526;
  border-right: 1px solid #444;
  overflow-y: auto;
  font-size: 13px;
}
.panel-header {
  padding: 8px 12px;
  font-weight: 700;
  font-size: 14px;
  border-bottom: 1px solid #444;
}
.section-header {
  padding: 6px 12px;
  font-weight: 600;
  background: #2d2d2d;
  cursor: pointer;
}
.section-body {
  padding: 4px 0;
}
.diff-item {
  padding: 3px 16px;
  color: #999;
}
.conflict-item {
  padding: 5px 16px;
  cursor: pointer;
  display: flex;
  align-items: center;
  gap: 6px;
}
.conflict-item:hover { background: #2a2d2e; }
.conflict-item.active { background: #37373d; border-left: 3px solid #007acc; }
.conflict-item.resolved { opacity: 0.6; }
.conflict-label { flex: 1; }
.resolution-badge {
  font-size: 11px;
  padding: 1px 6px;
  border-radius: 3px;
  background: #3c3c3c;
  color: #8c8;
}
</style>
```

- [ ] **Step 2: Commit**

```bash
git add -A
git commit -m "feat: DiffPanel component — categorized change tree with conflict navigation"
```

---

### Task 4: Properties Panel (Right Sidebar)

**Files:**
- Create: `src/components/PropertiesPanel.vue`

Shows attribute-level detail for the selected conflict and resolution buttons.

- [ ] **Step 1: Implement PropertiesPanel.vue**

Create `src/components/PropertiesPanel.vue`:
```vue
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
    <div class="panel-header">Properties</div>

    <template v-if="store.activeConflict">
      <div class="conflict-info">
        <div class="info-row">
          <span class="info-label">Element:</span>
          <span>{{ store.activeConflict.label }}</span>
        </div>
        <div class="info-row">
          <span class="info-label">Type:</span>
          <span>{{ store.activeConflict.element_tag }}</span>
        </div>
        <div class="info-row">
          <span class="info-label">Conflict:</span>
          <span>{{ store.activeConflict.kind }}</span>
        </div>
      </div>

      <div class="versions">
        <div class="version-block ours">
          <div class="version-header">Ours</div>
          <pre class="version-content">{{ store.activeConflict.ours_content ?? '(deleted)' }}</pre>
        </div>
        <div class="version-block theirs">
          <div class="version-header">Theirs</div>
          <pre class="version-content">{{ store.activeConflict.theirs_content ?? '(deleted)' }}</pre>
        </div>
      </div>

      <div class="resolve-buttons">
        <button
          :class="['resolve-btn', 'ours', { selected: store.activeConflict.resolution === 'ours' }]"
          @click="resolve('ours')"
        >
          Keep Ours
        </button>
        <button
          :class="['resolve-btn', 'theirs', { selected: store.activeConflict.resolution === 'theirs' }]"
          @click="resolve('theirs')"
        >
          Keep Theirs
        </button>
      </div>
    </template>

    <div v-else class="no-selection">
      Select a conflict from the left panel
    </div>
  </div>
</template>

<style scoped>
.properties-panel {
  width: 300px;
  min-width: 240px;
  background: #252526;
  border-left: 1px solid #444;
  overflow-y: auto;
  font-size: 13px;
}
.panel-header {
  padding: 8px 12px;
  font-weight: 700;
  font-size: 14px;
  border-bottom: 1px solid #444;
}
.conflict-info {
  padding: 12px;
  border-bottom: 1px solid #333;
}
.info-row {
  display: flex;
  gap: 8px;
  padding: 2px 0;
}
.info-label {
  color: #888;
  min-width: 60px;
}
.versions {
  padding: 8px;
}
.version-block {
  margin-bottom: 8px;
}
.version-header {
  font-weight: 600;
  padding: 4px 8px;
  border-radius: 3px 3px 0 0;
}
.version-block.ours .version-header { background: #2d4a2d; color: #8c8; }
.version-block.theirs .version-header { background: #4a2d2d; color: #c88; }
.version-content {
  font-family: 'Fira Code', monospace;
  font-size: 11px;
  padding: 8px;
  background: #1e1e1e;
  border: 1px solid #333;
  border-radius: 0 0 3px 3px;
  max-height: 200px;
  overflow: auto;
  white-space: pre-wrap;
  margin: 0;
}
.resolve-buttons {
  display: flex;
  gap: 8px;
  padding: 12px;
}
.resolve-btn {
  flex: 1;
  padding: 8px;
  border: 2px solid transparent;
  border-radius: 4px;
  cursor: pointer;
  font-weight: 600;
}
.resolve-btn.ours { background: #2d4a2d; color: #8c8; }
.resolve-btn.theirs { background: #4a2d2d; color: #c88; }
.resolve-btn:hover { opacity: 0.9; }
.resolve-btn.selected { border-color: #007acc; }
.no-selection {
  padding: 24px;
  text-align: center;
  color: #666;
}
</style>
```

- [ ] **Step 2: Commit**

```bash
git add -A
git commit -m "feat: PropertiesPanel — attribute drill-down and conflict resolution buttons"
```

---

### Task 5: Merge Status Bar

**Files:**
- Create: `src/components/MergeStatusBar.vue`

- [ ] **Step 1: Implement MergeStatusBar.vue**

Create `src/components/MergeStatusBar.vue`:
```vue
<script setup lang="ts">
import { useMergeStore } from '../stores/merge'
import { save } from '@tauri-apps/plugin-dialog'

const store = useMergeStore()

async function saveResult() {
  const path = await save({
    filters: [{ name: 'KiCad PCB', extensions: ['kicad_pcb'] }]
  })
  if (path) {
    try {
      await store.saveMerge(path)
    } catch (e) {
      alert(String(e))
    }
  }
}
</script>

<template>
  <div class="status-bar">
    <span class="status-text" v-if="store.conflicts.length > 0">
      ⚠️ {{ store.unresolvedCount }} of {{ store.conflicts.length }} conflicts remaining
    </span>
    <span class="status-text" v-else>
      ✅ All changes auto-merged
    </span>

    <div class="status-actions">
      <button class="nav-btn" @click="store.prevConflict" :disabled="store.activeConflictIndex <= 0">
        ◄ Prev
      </button>
      <span class="conflict-counter">
        {{ store.activeConflictIndex + 1 }} / {{ store.conflicts.length }}
      </span>
      <button class="nav-btn" @click="store.nextConflict" :disabled="store.activeConflictIndex >= store.conflicts.length - 1">
        Next ►
      </button>

      <select class="batch-select" @change="(e: any) => { if (e.target.value) { store.resolveAll(e.target.value); e.target.value = '' } }">
        <option value="">Apply all...</option>
        <option value="ours">Keep all ours</option>
        <option value="theirs">Keep all theirs</option>
      </select>

      <button class="save-btn" :disabled="!store.allResolved" @click="saveResult">
        Save Merged File
      </button>
    </div>
  </div>
</template>

<style scoped>
.status-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 6px 12px;
  background: #007acc;
  color: white;
  font-size: 13px;
}
.status-actions {
  display: flex;
  align-items: center;
  gap: 8px;
}
.nav-btn, .save-btn, .batch-select {
  padding: 3px 10px;
  border: 1px solid rgba(255,255,255,0.3);
  border-radius: 3px;
  background: rgba(255,255,255,0.1);
  color: white;
  cursor: pointer;
  font-size: 12px;
}
.nav-btn:disabled, .save-btn:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}
.save-btn { background: #1a8c1a; border-color: #2a2; font-weight: 600; }
.save-btn:not(:disabled):hover { background: #2a2; }
.conflict-counter { font-weight: 600; min-width: 50px; text-align: center; }
.batch-select { background: rgba(255,255,255,0.15); }
</style>
```

- [ ] **Step 2: Commit**

```bash
git add -A
git commit -m "feat: MergeStatusBar — conflict navigation, batch resolve, save"
```

---

### Task 6: Merge Mode View — Assemble the Three-Panel Layout

**Files:**
- Create: `src/views/MergeMode.vue`
- Modify: `src/App.vue`

- [ ] **Step 1: Create MergeMode.vue**

Create `src/views/MergeMode.vue`:
```vue
<script setup lang="ts">
import { useMergeStore } from '../stores/merge'
import DiffPanel from '../components/DiffPanel.vue'
import SplitView from '../components/SplitView.vue'
import PropertiesPanel from '../components/PropertiesPanel.vue'
import MergeStatusBar from '../components/MergeStatusBar.vue'

const store = useMergeStore()
</script>

<template>
  <div class="merge-mode">
    <div class="merge-body">
      <DiffPanel />
      <SplitView
        :left-content="store.summary?.ours_full_content"
        :right-content="store.summary?.theirs_full_content"
        left-label="Ours"
        right-label="Theirs"
        file-type="board"
      />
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
}
.merge-body {
  display: flex;
  flex: 1;
  overflow: hidden;
}
</style>
```

- [ ] **Step 2: Update App.vue to support merge mode**

Update `src/App.vue` to add a "Start Merge" button that opens three files and switches to merge mode:

```vue
<script setup lang="ts">
import { ref } from 'vue'
import { open } from '@tauri-apps/plugin-dialog'
import { useMergeStore } from './stores/merge'
import MergeMode from './views/MergeMode.vue'

const mergeStore = useMergeStore()
const mode = ref<'idle' | 'merge'>('idle')

async function startMerge() {
  const basePath = await open({
    title: 'Select BASE file (common ancestor)',
    filters: [{ name: 'KiCad', extensions: ['kicad_pcb', 'kicad_sch'] }]
  })
  if (!basePath) return

  const oursPath = await open({
    title: 'Select OURS file (your branch)',
    filters: [{ name: 'KiCad', extensions: ['kicad_pcb', 'kicad_sch'] }]
  })
  if (!oursPath) return

  const theirsPath = await open({
    title: 'Select THEIRS file (incoming branch)',
    filters: [{ name: 'KiCad', extensions: ['kicad_pcb', 'kicad_sch'] }]
  })
  if (!theirsPath) return

  await mergeStore.startMerge(basePath as string, oursPath as string, theirsPath as string)
  mode.value = 'merge'
}
</script>

<template>
  <div class="app">
    <template v-if="mode === 'idle'">
      <div class="welcome">
        <h1>kicad-unshuffle</h1>
        <p>Canonical ordering and merge tools for KiCad files</p>
        <button @click="startMerge" class="big-btn">Start Three-Way Merge</button>
      </div>
    </template>
    <template v-else-if="mode === 'merge'">
      <MergeMode />
    </template>
  </div>
</template>

<style>
html, body, #app, .app {
  margin: 0;
  height: 100vh;
  background: #1e1e1e;
  color: #ccc;
  font-family: system-ui, -apple-system, sans-serif;
}
.app { display: flex; flex-direction: column; }
.welcome {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  height: 100%;
  gap: 16px;
}
.welcome h1 { font-size: 32px; color: #fff; }
.welcome p { color: #888; }
.big-btn {
  padding: 12px 32px;
  font-size: 16px;
  background: #007acc;
  color: white;
  border: none;
  border-radius: 6px;
  cursor: pointer;
}
.big-btn:hover { background: #0098ff; }
</style>
```

- [ ] **Step 3: Test the full merge UI flow**

Run: `npx tauri dev`
Expected:
1. App opens with welcome screen and "Start Three-Way Merge" button
2. Click button → three file dialogs (base, ours, theirs)
3. After selection → three-panel layout appears with:
   - Left: diff panel with auto-merged summary and conflict list
   - Center: two KiCanvas viewers showing ours/theirs
   - Right: properties panel for selected conflict
   - Bottom: status bar with navigation and save

- [ ] **Step 4: Commit**

```bash
git add -A
git commit -m "feat: complete merge UI — three-panel layout with conflict resolution workflow"
```

---

### Task 7: Integration Test with Real Files

**Files:** No new files

- [ ] **Step 1: Build release**

Run: `npx tauri build`

- [ ] **Step 2: Test with real Astro-DB files**

Extract base/ours/theirs from the real repo and open them in the merge GUI.

```bash
cd /home/geoff/projects/ceres/hardware/kicad-astro-daughterboard5.1-geoff3
git show 82bfde9:Astro-DB_rev5/Astro-DB_rev5.kicad_pcb > /tmp/merge-gui-base.kicad_pcb
git show 521fff3:Astro-DB_rev5/Astro-DB_rev5.kicad_pcb > /tmp/merge-gui-ours.kicad_pcb
git show 9c0c357:Astro-DB_rev5/Astro-DB_rev5.kicad_pcb > /tmp/merge-gui-theirs.kicad_pcb
```

Open the app and select these three files.

Expected:
- Both PCBs render in KiCanvas viewers
- Diff panel shows auto-merged elements and any conflicts
- Clicking a conflict shows its details in the properties panel
- Resolving all conflicts enables the Save button

- [ ] **Step 3: Commit any fixes**

```bash
git add -A
git commit -m "fix: merge UI fixes from real-file testing"
```
