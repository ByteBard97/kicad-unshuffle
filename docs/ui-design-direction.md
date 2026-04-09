# kicad-unshuffle UI Design Direction

## Decision: Concept 1 (landing) + Concept 2 (merge view), Technical Brutalism

Based on review of four Stitch-generated concepts on 2026-04-08.

### Design System: Technical Brutalism
- 0px border-radius everywhere
- Deep dark palette: #131313 base, #0e0e0e recessed, #2a2a2a elevated
- Boundaries via tonal shifts, not lines ("No-Line Rule")
- Conflict colors: green (#78dc77) for ours/accepted, red-orange (#ffb5a0) for theirs, yellow (#dbc90a) for unresolved
- Monospace for all technical data (coordinates, values, S-expressions)
- Space Grotesk for display/labels
- No glassmorphism — solid surfaces for contrast against KiCanvas PCB renders

### Landing Page (from Concept 1)
- Top nav: KICAD-UNSHUFFLE | Normalize | Merge | Git | History
- Left sidebar: project root, Differences/Files/Layers/History nav
- Main content: two cards — "Normalize Files" (with Execute button + staged file count) and "Git Status" (branch, uncommitted changes)
- Alert banner: "MERGE CONFLICTS DETECTED" with yellow warning, Launch Merge Tool button
- Bottom: Active Conflicts & Recent Files list with per-file status badges, collaborator avatars, conflict counts

### Merge View (from Concept 2)
- Three-panel layout:
  - **Left (260px):** Differences panel — component list with type icons + status (CONFLICT/RESOLVED/MODIFIED). Add "RESOLVE ALL" button from Concept 3
  - **Center (flex):** Side-by-side PCB/schematic renders. OURS (LOCAL) with green header, THEIRS (REMOTE) with orange header. Layer + coordinate labels. **Views MUST be synced** — same zoom, same pan
  - **Right (280px):** Component Properties — property table with LOCAL vs REMOTE columns, changed values highlighted. "HUMAN INTERVENTION REQUIRED" warning card for conflicts. Accept Ours / Accept Theirs buttons
- Bottom bar: Previous / Skip / Next navigation + Apply button

### What to drop
- Glassmorphism (Concepts 3/4) — fights with KiCanvas renders
- Bottom toolbar with Route/Optimize/Export (Concepts 3/4) — scope creep, not merge operations
- Raw S-expression snippets in landing page conflict preview — replace with human-readable summaries
- Schematic/PCB/3D View/BOM tabs (Concept 4) — this is a merge tool, not a full viewer
- Extra WORKSPACE/LAYERS/NETLIST/FOOTPRINTS/CONSOLE nav (Concept 3) — too much for focused merge flow

### What to add
- "RESOLVE ALL" dropdown (keep all ours / keep all theirs) from Concept 3
- Conflict counter in status bar: "2 of 3 conflicts remaining"
- Keyboard shortcuts: arrow keys for prev/next conflict, O for ours, T for theirs

### Reference files
- `concepts/stitch-concept1/` — Landing page (Technical Brutalism)
- `concepts/stitch-concept2/` — Merge view (Technical Brutalism)
- `concepts/stitch-concept3/` — Merge view (Glass variant — rejected)
- `concepts/stitch-concept4/` — Landing page (Glass variant — rejected)
