export interface RepoInfo {
  path: string
  branches: string[]
}

export interface RepoFileInfo {
  path: string
  change_type: string
}

export interface RepoPrepResult {
  base_oid: string
  ours_rev: string
  theirs_rev: string
  files: RepoFileInfo[]
}
