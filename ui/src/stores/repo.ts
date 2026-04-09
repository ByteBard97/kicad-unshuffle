import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import type { RepoInfo, RepoPrepResult } from '../types/repo'

const RECENT_REPOS_KEY = 'kicad-unshuffle-recent-repos'

function loadRecentRepos(): string[] {
  try { return JSON.parse(localStorage.getItem(RECENT_REPOS_KEY) || '[]') } catch { return [] }
}

function saveRecentRepos(repos: string[]) {
  try { localStorage.setItem(RECENT_REPOS_KEY, JSON.stringify(repos)) } catch {}
}

export const useRepoStore = defineStore('repo', () => {
  const repoInfo = ref<RepoInfo | null>(null)
  const prepResult = ref<RepoPrepResult | null>(null)
  const oursBranch = ref<string | null>(null)
  const theirsBranch = ref<string | null>(null)
  const loading = ref(false)
  const error = ref<string | null>(null)
  const recentRepos = ref<string[]>(loadRecentRepos())

  const branches = computed(() => repoInfo.value?.branches ?? [])
  const files = computed(() => prepResult.value?.files ?? [])

  async function openRepo(path: string) {
    loading.value = true
    error.value = null
    prepResult.value = null
    oursBranch.value = null
    theirsBranch.value = null
    try {
      repoInfo.value = await invoke<RepoInfo>('open_repo', { repoPath: path })
      // Add to recent repos (move to top if already present)
      const filtered = recentRepos.value.filter(r => r !== path)
      recentRepos.value = [path, ...filtered].slice(0, 10)
      saveRecentRepos(recentRepos.value)
    } catch (e) {
      error.value = String(e)
    } finally {
      loading.value = false
    }
  }

  async function selectBranches(ours: string, theirs: string) {
    if (!repoInfo.value) return
    oursBranch.value = ours
    theirsBranch.value = theirs
    loading.value = true
    error.value = null
    try {
      prepResult.value = await invoke<RepoPrepResult>('list_changed_files', {
        repoPath: repoInfo.value.path,
        ours,
        theirs,
      })
    } catch (e) {
      error.value = String(e)
    } finally {
      loading.value = false
    }
  }

  return {
    repoInfo, prepResult, oursBranch, theirsBranch,
    loading, error, branches, files, recentRepos,
    openRepo, selectBranches,
  }
})
