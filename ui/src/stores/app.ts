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
