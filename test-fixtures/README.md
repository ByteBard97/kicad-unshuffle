# Test Fixtures for kicad-unshuffle

Real-world merge scenarios extracted from the Astro-DB daughterboard project history.
Each directory contains `base.kicad_*`, `ours.kicad_*`, and `theirs.kicad_*`.

## Scenarios

### trivial-schematic-merge (Bluetooth.kicad_sch)
- **Difficulty:** Trivial
- **Source:** kicad-astro-daughterboard merge 3a6b7bd
- **What happened:** Minor annotation changes on one side, 6 lines different
- **Expected result:** 136 unchanged, 3 auto-merged, 0 conflicts
- **Merge time:** ~11ms
- **Good for:** Sanity check that the tool doesn't break clean files

### simple-schematic-merge (Power_Misc.kicad_sch)
- **Difficulty:** Simple
- **Source:** kicad-astro-daughterboard merge 3a6b7bd
- **What happened:** Power supply schematic with ~1000 lines changed on one side
- **Expected result:** 8 unchanged, 154 auto-merged, 0 conflicts
- **Merge time:** ~13ms
- **Good for:** Testing auto-merge of moderate schematic changes

### medium-schematic-merge (uC_Peripherals.kicad_sch)
- **Difficulty:** Medium
- **Source:** kicad-astro-daughterboard5.1 merge 8927bb8
- **What happened:** Watchdog circuit replacement (TPS3435), erase switch, WDT_EN bus
  changes on both branches. Both sides modified the same schematic sheet.
- **Expected result:** 333 unchanged, 0 auto-merged, 0 conflicts (raw files)
  Note: repo-merge with normalization shows 34 conflicts due to sort reordering
- **Merge time:** ~29ms
- **Good for:** Testing the tool's behavior with co-edited schematics

### scenario1-pcb-merge (Astro-DB_rev5.kicad_pcb)
- **Difficulty:** Hard (33MB file)
- **Source:** kicad-astro-daughterboard5.1 merge 8927bb8
- **What happened:** Two engineers edited the same 33MB PCB on separate branches.
  One added silkscreen labels + LED components, other added migration scripts.
- **Expected result:** 1244 unchanged, 11482 auto-merged, 0 conflicts
- **Merge time:** ~2.9s
- **Good for:** Performance testing on large files, PCB auto-merge validation

### scenario1-led-schematic (LED_Drivers.kicad_sch)
- **Difficulty:** Hard (heavily co-edited)
- **Source:** kicad-astro-daughterboard5.1 merge 8927bb8
- **What happened:** Boss added LED indicators and power jumper components while
  Geoff's branch had the same base. Theirs is 130KB vs 72KB base — major additions.
- **Expected result:** 6 unchanged, 144 auto-merged, 0 conflicts
- **Merge time:** ~9ms
- **Good for:** Testing merge with large additions on one side

## How to use

### CLI
```bash
kicad-unshuffle merge test-fixtures/<scenario>/base.kicad_* \
  test-fixtures/<scenario>/ours.kicad_* \
  test-fixtures/<scenario>/theirs.kicad_* \
  --output /tmp/merged-output.kicad_*
```

### Tauri app
1. Launch kicad-unshuffle-gui
2. Click "Three-Way Merge (Files)"
3. Select base, ours, theirs from any scenario directory
4. Resolve conflicts (if any) and save

### Verification
```bash
# Verify KiCad can open the merged file
kicad-cli sch export pdf --output /tmp/verify.pdf /tmp/merged-output.kicad_sch
kicad-cli pcb export svg --output /tmp/verify.svg --layers "F.Cu" /tmp/merged-output.kicad_pcb
```
