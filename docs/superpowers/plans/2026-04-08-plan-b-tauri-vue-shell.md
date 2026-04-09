# Plan B: Tauri + Vue Shell with KiCanvas — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build a cross-platform desktop app using Tauri + Vue 3 that can open and render KiCad PCB and schematic files using KiCanvas, with a split-view layout that will later host the merge UI.

**Architecture:** Tauri provides the Rust backend (reusing the existing kicad-unshuffle crate) and native desktop shell. Vue 3 provides the reactive frontend. KiCanvas is embedded as a web component (`<kicanvas-embed>`) for rendering KiCad files. The app can open files via native file dialogs and render them in a split-view layout.

**Tech Stack:** Tauri 2, Vue 3 (Composition API), Vite, TypeScript, KiCanvas, Pinia (state management)

**Prerequisite:** Plan A (merge engine) must be complete.

---

## File Structure

```
kicad-unshuffle/
├── Cargo.toml              # Workspace root
├── crates/
│   └── core/               # Existing library code (moved from src/)
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           ├── sexpr/
│           ├── sort/
│           ├── merge/
│           └── json_sort.rs
├── src-tauri/               # Tauri backend
│   ├── Cargo.toml           # Depends on kicad-unshuffle-core
│   ├── tauri.conf.json
│   ├── src/
│   │   ├── main.rs          # Tauri entry point
│   │   └── commands.rs      # #[tauri::command] functions
│   └── icons/
└── src/                     # Vue frontend
    ├── index.html
    ├── package.json
    ├── vite.config.ts
    ├── tsconfig.json
    ├── public/
    │   └── kicanvas.js      # Bundled KiCanvas
    ├── App.vue
    ├── components/
    │   ├── KiCanvasViewer.vue    # Wrapper around <kicanvas-embed>
    │   ├── SplitView.vue         # Two synced KiCanvas viewers
    │   ├── FileToolbar.vue       # Open file buttons, file info
    │   └── StatusBar.vue         # Bottom status bar
    ├── stores/
    │   └── app.ts               # Pinia store — loaded files, view state
    └── styles/
        └── main.css
```

---

### Task 1: Restructure as Cargo Workspace

**Why:** The existing `src/` contains both the library and the CLI binary. To share the library between the CLI and Tauri, we need a workspace with the core logic as a separate crate.

**Files:**
- Create: `Cargo.toml` (workspace root)
- Move: `src/` → `crates/core/src/`
- Create: `crates/core/Cargo.toml`
- Create: `crates/cli/Cargo.toml` (the existing CLI)
- Move: `src/main.rs` → `crates/cli/src/main.rs`

- [ ] **Step 1: Create workspace Cargo.toml**

Create workspace root `Cargo.toml`:
```toml
[workspace]
members = ["crates/core", "crates/cli", "src-tauri"]
resolver = "2"
```

- [ ] **Step 2: Move core library**

```bash
mkdir -p crates/core/src crates/cli/src
# Move library code to core crate
mv src/sexpr crates/core/src/
mv src/sort crates/core/src/
mv src/merge crates/core/src/
mv src/json_sort.rs crates/core/src/
mv src/lib.rs crates/core/src/
# Move CLI binary
mv src/main.rs crates/cli/src/
```

- [ ] **Step 3: Create core Cargo.toml**

Create `crates/core/Cargo.toml`:
```toml
[package]
name = "kicad-unshuffle-core"
version = "0.1.0"
edition = "2021"

[dependencies]
anyhow = "1"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "0.8"
```

- [ ] **Step 4: Create CLI Cargo.toml**

Create `crates/cli/Cargo.toml`:
```toml
[package]
name = "kicad-unshuffle"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "kicad-unshuffle"
path = "src/main.rs"

[dependencies]
kicad-unshuffle-core = { path = "../core" }
clap = { version = "4", features = ["derive"] }
anyhow = "1"
```

- [ ] **Step 5: Update CLI imports**

Update `crates/cli/src/main.rs` to use `kicad_unshuffle_core::` instead of `kicad_unshuffle::`.

- [ ] **Step 6: Verify workspace builds and tests pass**

Run: `cargo build && cargo test`
Expected: All existing tests pass

- [ ] **Step 7: Commit**

```bash
git add -A
git commit -m "refactor: restructure as Cargo workspace with core and cli crates"
```

---

### Task 2: Initialize Tauri + Vue App

**Files:**
- Create: `src-tauri/` (Tauri backend)
- Create: `src/` (Vue frontend)
- Create: `package.json`, `vite.config.ts`, `tsconfig.json`

- [ ] **Step 1: Initialize the Vue frontend with Vite**

```bash
cd /home/geoff/projects/ceres/hardware/kicad-unshuffle
npm create vite@latest . -- --template vue-ts
# When prompted about existing files, choose to proceed
npm install
```

- [ ] **Step 2: Add Tauri**

```bash
npm install -D @tauri-apps/cli@latest
npx tauri init
# Project name: kicad-unshuffle
# Window title: kicad-unshuffle
# Web assets: ../dist
# Dev URL: http://localhost:5173
# Dev command: npm run dev
# Build command: npm run build
```

- [ ] **Step 3: Add Tauri API package**

```bash
npm install @tauri-apps/api@latest
```

- [ ] **Step 4: Configure src-tauri/Cargo.toml to depend on core**

Add to `src-tauri/Cargo.toml` dependencies:
```toml
[dependencies]
kicad-unshuffle-core = { path = "../crates/core" }
```

- [ ] **Step 5: Add Pinia for state management**

```bash
npm install pinia
```

- [ ] **Step 6: Verify the app launches**

Run: `npx tauri dev`
Expected: A native window opens showing the Vite default page

- [ ] **Step 7: Commit**

```bash
git add -A
git commit -m "feat: initialize Tauri + Vue 3 desktop app"
```

---

### Task 3: Integrate KiCanvas

**Files:**
- Create: `public/kicanvas.js` (bundled from kicanvas repo)
- Create: `src/components/KiCanvasViewer.vue`

- [ ] **Step 1: Build and copy KiCanvas bundle**

```bash
cd /home/geoff/projects/ceres/hardware/kicanvas
npm install && npm run build
cp build/kicanvas.js /home/geoff/projects/ceres/hardware/kicad-unshuffle/public/
```

- [ ] **Step 2: Load KiCanvas in index.html**

Add to `index.html` `<head>`:
```html
<script type="module" src="/kicanvas.js"></script>
```

- [ ] **Step 3: Create KiCanvasViewer.vue component**

Create `src/components/KiCanvasViewer.vue`:
```vue
<script setup lang="ts">
import { ref, watch, onMounted } from 'vue'

const props = defineProps<{
  content?: string       // Inline S-expression content
  fileName?: string      // Display name for the file
  fileType?: string      // "board" or "schematic"
}>()

const containerRef = ref<HTMLElement | null>(null)

watch(() => props.content, () => {
  updateViewer()
})

onMounted(() => {
  updateViewer()
})

function updateViewer() {
  if (!containerRef.value || !props.content) return

  // Clear previous content
  containerRef.value.innerHTML = ''

  const embed = document.createElement('kicanvas-embed')
  embed.setAttribute('controls', 'basic')
  embed.setAttribute('controlslist', 'nodownload')

  const source = document.createElement('kicanvas-source')
  const name = props.fileName || (props.fileType === 'board' ? 'file.kicad_pcb' : 'file.kicad_sch')
  source.setAttribute('name', name)
  source.textContent = props.content
  
  embed.appendChild(source)
  containerRef.value.appendChild(embed)
}
</script>

<template>
  <div ref="containerRef" class="kicanvas-container"></div>
</template>

<style scoped>
.kicanvas-container {
  width: 100%;
  height: 100%;
}
.kicanvas-container :deep(kicanvas-embed) {
  width: 100%;
  height: 100%;
}
</style>
```

- [ ] **Step 4: Create the SplitView component**

Create `src/components/SplitView.vue`:
```vue
<script setup lang="ts">
import KiCanvasViewer from './KiCanvasViewer.vue'

defineProps<{
  leftContent?: string
  rightContent?: string
  leftLabel?: string
  rightLabel?: string
  fileType?: string
}>()
</script>

<template>
  <div class="split-view">
    <div class="split-pane">
      <div class="pane-header">{{ leftLabel || 'Ours' }}</div>
      <KiCanvasViewer
        :content="leftContent"
        :file-type="fileType"
        :file-name="leftLabel"
      />
    </div>
    <div class="split-divider" />
    <div class="split-pane">
      <div class="pane-header">{{ rightLabel || 'Theirs' }}</div>
      <KiCanvasViewer
        :content="rightContent"
        :file-type="fileType"
        :file-name="rightLabel"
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
  padding: 4px 12px;
  font-weight: 600;
  font-size: 13px;
  background: #2c2c2c;
  color: #ccc;
  border-bottom: 1px solid #444;
}
.split-divider {
  width: 4px;
  background: #444;
  cursor: col-resize;
}
</style>
```

- [ ] **Step 5: Test by loading a KiCad file**

Wire up a minimal App.vue that loads a hardcoded test file and displays it in the KiCanvasViewer.

Run: `npx tauri dev`
Expected: The KiCad file renders in the Tauri window.

- [ ] **Step 6: Commit**

```bash
git add -A
git commit -m "feat: KiCanvas viewer and split-view components"
```

---

### Task 4: Tauri Commands — File Open and Read

**Files:**
- Create: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/main.rs`
- Create: `src/stores/app.ts`
- Modify: `src/App.vue`

- [ ] **Step 1: Implement Tauri commands**

Create `src-tauri/src/commands.rs`:
```rust
use std::path::PathBuf;
use tauri::command;

#[command]
pub async fn read_kicad_file(path: String) -> Result<String, String> {
    std::fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read {}: {}", path, e))
}

#[command]
pub async fn get_file_type(path: String) -> Result<String, String> {
    let ext = PathBuf::from(&path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_string();
    match ext.as_str() {
        "kicad_pcb" => Ok("board".to_string()),
        "kicad_sch" => Ok("schematic".to_string()),
        _ => Ok("unknown".to_string()),
    }
}
```

- [ ] **Step 2: Register commands in Tauri main**

Update `src-tauri/src/main.rs`:
```rust
mod commands;

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            commands::read_kicad_file,
            commands::get_file_type,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 3: Create Pinia store**

Create `src/stores/app.ts`:
```typescript
import { defineStore } from 'pinia'
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'

export const useAppStore = defineStore('app', () => {
  const leftContent = ref<string | null>(null)
  const rightContent = ref<string | null>(null)
  const leftLabel = ref('Ours')
  const rightLabel = ref('Theirs')
  const fileType = ref<string>('board')

  async function openLeft(path: string) {
    leftContent.value = await invoke<string>('read_kicad_file', { path })
    fileType.value = await invoke<string>('get_file_type', { path })
    leftLabel.value = path.split('/').pop() || 'Ours'
  }

  async function openRight(path: string) {
    rightContent.value = await invoke<string>('read_kicad_file', { path })
    rightLabel.value = path.split('/').pop() || 'Theirs'
  }

  return { leftContent, rightContent, leftLabel, rightLabel, fileType, openLeft, openRight }
})
```

- [ ] **Step 4: Wire up App.vue with file open dialog**

Update `src/App.vue` to use Tauri's file dialog and the SplitView:
```vue
<script setup lang="ts">
import { open } from '@tauri-apps/plugin-dialog'
import { useAppStore } from './stores/app'
import SplitView from './components/SplitView.vue'

const store = useAppStore()

async function openLeft() {
  const path = await open({
    filters: [{ name: 'KiCad', extensions: ['kicad_pcb', 'kicad_sch'] }]
  })
  if (path) await store.openLeft(path as string)
}

async function openRight() {
  const path = await open({
    filters: [{ name: 'KiCad', extensions: ['kicad_pcb', 'kicad_sch'] }]
  })
  if (path) await store.openRight(path as string)
}
</script>

<template>
  <div class="app">
    <div class="toolbar">
      <button @click="openLeft">Open Left</button>
      <button @click="openRight">Open Right</button>
    </div>
    <SplitView
      :left-content="store.leftContent ?? undefined"
      :right-content="store.rightContent ?? undefined"
      :left-label="store.leftLabel"
      :right-label="store.rightLabel"
      :file-type="store.fileType"
    />
  </div>
</template>

<style>
html, body, #app, .app {
  margin: 0;
  height: 100vh;
  background: #1e1e1e;
  color: #ccc;
  font-family: system-ui, sans-serif;
}
.app {
  display: flex;
  flex-direction: column;
}
.toolbar {
  display: flex;
  gap: 8px;
  padding: 8px;
  background: #2c2c2c;
  border-bottom: 1px solid #444;
}
.toolbar button {
  padding: 4px 12px;
  background: #3c3c3c;
  color: #ccc;
  border: 1px solid #555;
  border-radius: 4px;
  cursor: pointer;
}
.toolbar button:hover {
  background: #4c4c4c;
}
</style>
```

- [ ] **Step 5: Test the full flow**

Run: `npx tauri dev`
Expected: Click "Open Left" → pick a .kicad_pcb → it renders. Same for right. Two side-by-side viewers.

- [ ] **Step 6: Commit**

```bash
git add -A
git commit -m "feat: Tauri commands for file open, Pinia store, App.vue with split view"
```
