import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { MergeSummary } from '../types/merge'

export const useMergeStore = defineStore('merge', () => {
  const summary = ref<MergeSummary | null>(null)
  const activeConflictIndex = ref(0)
  const loading = ref(false)
  const error = ref<string | null>(null)

  // Currently selected element in the diff panel
  const selectedIdentity = ref<string | null>(null)
  const selectedLabel = ref<string | null>(null)

  function selectElement(identity: string, label: string) {
    selectedIdentity.value = identity
    selectedLabel.value = label
  }

  const conflicts = computed(() => summary.value?.conflicts ?? [])
  const activeConflict = computed(() => conflicts.value[activeConflictIndex.value] ?? null)
  const unresolvedCount = computed(() =>
    conflicts.value.filter(c => !c.resolution).length
  )
  const allResolved = computed(() =>
    conflicts.value.length === 0 || unresolvedCount.value === 0
  )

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
    selectedIdentity, selectedLabel,
    startMerge, resolveConflict, resolveAll, saveMerge,
    goToConflict, nextConflict, prevConflict, selectElement,
  }
})
