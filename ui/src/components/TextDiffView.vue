<script setup lang="ts">
import { computed, ref } from 'vue'
import { useMergeStore } from '../stores/merge'

const store = useMergeStore()
const showUnchanged = ref(true)

const selectedElementSexpr = computed(() => {
  if (!store.selectedIdentity || !store.summary) return null

  const identity = store.selectedIdentity
  const uuidMatch = identity.match(/^uuid:(.+)$/)
  const uuid = uuidMatch ? uuidMatch[1] : null

  if (!uuid) return null

  const oursBlock = extractBlock(store.summary.ours_full_content, uuid)
  const theirsBlock = extractBlock(store.summary.theirs_full_content, uuid)

  return { ours: oursBlock, theirs: theirsBlock }
})

function extractBlock(content: string, uuid: string): string | null {
  if (!content) return null
  const idx = content.indexOf(uuid)
  if (idx < 0) return null

  let start = idx
  while (start > 0) {
    if (content[start] === '(' && start > 0 && content[start - 1] === '\t') {
      if (start > 1 && (content[start - 2] === '\n' || content[start - 2] === '\r')) {
        break
      }
    }
    start--
  }

  let end = start
  let depth = 0
  while (end < content.length) {
    if (content[end] === '(') depth++
    if (content[end] === ')') {
      depth--
      if (depth === 0) { end++; break }
    }
    end++
  }

  return content.substring(start, end).trim()
}

// Syntax-highlight a line of S-expression
function highlight(line: string): string {
  return line
    // Quoted strings → orange
    .replace(/"([^"\\]|\\.)*"/g, '<span class="hl-string">&quot;$&&quot;</span>')
    // Fix: the above doubled quotes, use a different approach
    .replace(/"([^"\\]|\\.)*"/g, (match) => `<span class="hl-string">${escHtml(match)}</span>`)
    // Numbers (standalone) → cyan
    .replace(/\b(-?\d+\.?\d*)\b/g, '<span class="hl-number">$1</span>')
    // Parens → dim
    .replace(/([()])/g, '<span class="hl-paren">$1</span>')
}

// Actually, the replace chain above is messy. Let me do a proper tokenizer:
function highlightLine(raw: string): string {
  let result = ''
  let i = 0
  while (i < raw.length) {
    if (raw[i] === '"') {
      // Quoted string
      let end = i + 1
      while (end < raw.length) {
        if (raw[end] === '\\') { end += 2; continue }
        if (raw[end] === '"') { end++; break }
        end++
      }
      result += `<span class="hl-str">${escHtml(raw.substring(i, end))}</span>`
      i = end
    } else if (raw[i] === '(' || raw[i] === ')') {
      result += `<span class="hl-paren">${raw[i]}</span>`
      i++
    } else if (raw[i] === '(' || /[a-z_]/.test(raw[i])) {
      // Keyword/tag
      let end = i
      while (end < raw.length && /[a-z_A-Z0-9]/.test(raw[end])) end++
      const word = raw.substring(i, end)
      // Tags that follow ( are keywords
      if (i > 0 && raw[i - 1] === '(') {
        result += `<span class="hl-tag">${escHtml(word)}</span>`
      } else {
        result += `<span class="hl-kw">${escHtml(word)}</span>`
      }
      i = end
    } else if (/[-\d.]/.test(raw[i])) {
      // Number
      let end = i
      while (end < raw.length && /[-\d.eE]/.test(raw[end])) end++
      result += `<span class="hl-num">${escHtml(raw.substring(i, end))}</span>`
      i = end
    } else {
      result += escHtml(raw[i])
      i++
    }
  }
  return result
}

function escHtml(s: string): string {
  return s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
}

const diffLines = computed(() => {
  if (!selectedElementSexpr.value) return null
  const ours = selectedElementSexpr.value.ours || '(not present)'
  const theirs = selectedElementSexpr.value.theirs || '(not present)'

  const oursLines = ours.split('\n')
  const theirsLines = theirs.split('\n')
  const maxLen = Math.max(oursLines.length, theirsLines.length)

  const lines: { oursHtml: string; theirsHtml: string; ours: string; theirs: string; changed: boolean }[] = []
  for (let i = 0; i < maxLen; i++) {
    const a = oursLines[i] || ''
    const b = theirsLines[i] || ''
    lines.push({
      ours: a,
      theirs: b,
      oursHtml: highlightLine(a),
      theirsHtml: highlightLine(b),
      changed: a !== b,
    })
  }
  return lines
})

const visibleLines = computed(() => {
  if (!diffLines.value) return null
  if (showUnchanged.value) return diffLines.value
  return diffLines.value.filter(l => l.changed)
})

const changedCount = computed(() => diffLines.value?.filter(l => l.changed).length ?? 0)
const totalCount = computed(() => diffLines.value?.length ?? 0)
</script>

<template>
  <div class="text-diff">
    <template v-if="visibleLines">
      <div class="diff-toolbar">
        <span class="diff-stats">
          {{ changedCount }} changed / {{ totalCount }} lines
        </span>
        <label class="toggle-label">
          <input type="checkbox" v-model="showUnchanged" />
          Show unchanged lines
        </label>
      </div>
      <div class="diff-header">
        <div class="diff-col-header diff-col-header--a">A ({{ store.selectedLabel }})</div>
        <div class="diff-col-header diff-col-header--b">B ({{ store.selectedLabel }})</div>
      </div>
      <div class="diff-body">
        <div class="diff-scroll">
          <div
            v-for="(line, i) in visibleLines"
            :key="i"
            :class="['diff-row', { changed: line.changed, unchanged: !line.changed }]"
          >
            <span class="line-num">{{ i + 1 }}</span>
            <pre class="diff-cell diff-cell--a" v-html="line.oursHtml"></pre>
            <pre class="diff-cell diff-cell--b" v-html="line.theirsHtml"></pre>
          </div>
        </div>
      </div>
    </template>
    <div v-else class="no-selection">
      Select an element from the DIFFERENCES panel to see the text diff.
    </div>
  </div>
</template>

<style scoped>
.text-diff {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  background: #0e0e0e;
}
.diff-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 6px 12px;
  border-bottom: 1px solid #222;
  flex-shrink: 0;
}
.diff-stats {
  font-size: 11px;
  color: #888;
}
.toggle-label {
  font-size: 11px;
  color: #888;
  display: flex;
  align-items: center;
  gap: 6px;
  cursor: pointer;
}
.toggle-label input { accent-color: #78dc77; }
.diff-header {
  display: flex;
  border-bottom: 1px solid #2a2a2a;
  flex-shrink: 0;
}
.diff-col-header {
  flex: 1;
  padding: 6px 12px;
  font-size: 11px;
  font-weight: 700;
  letter-spacing: 0.05em;
  text-transform: uppercase;
}
.diff-col-header--a { color: #88aaff; }
.diff-col-header--b { color: #cc88ff; }
.diff-body {
  flex: 1;
  overflow: auto;
}
.diff-scroll {
  min-width: fit-content;
}
.diff-row {
  display: flex;
  font-family: 'JetBrains Mono', 'Fira Code', monospace;
  font-size: 11px;
  line-height: 1.6;
}
.diff-row.changed {
  background: #1a1a0e;
}
.diff-row.unchanged {
  opacity: 0.4;
}
.diff-row.changed .diff-cell--a {
  background: rgba(136, 170, 255, 0.06);
  border-left: 2px solid rgba(136, 170, 255, 0.3);
}
.diff-row.changed .diff-cell--b {
  background: rgba(204, 136, 255, 0.06);
  border-left: 2px solid rgba(204, 136, 255, 0.3);
}
.line-num {
  width: 36px;
  flex-shrink: 0;
  text-align: right;
  padding: 0 6px;
  color: #333;
  user-select: none;
}
.diff-cell {
  flex: 1;
  margin: 0;
  padding: 0 8px;
  white-space: pre;
  color: #888;
  border-right: 1px solid #1a1a1a;
  border-left: 2px solid transparent;
  min-width: 0;
}
.diff-row.changed .diff-cell {
  color: #ccc;
}
.no-selection {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  color: #555;
  font-size: 13px;
}

/* Syntax highlighting */
:deep(.hl-str) { color: #e8a838; }
:deep(.hl-tag) { color: #78dc77; }
:deep(.hl-kw) { color: #88aaff; }
:deep(.hl-num) { color: #5cd5e8; }
:deep(.hl-paren) { color: #555; }
</style>
