export interface ElementChangeInfo {
  identity: string
  label: string
  element_tag: string
  change_type: string  // Unchanged, ModifiedOurs, ModifiedTheirs, AddedOurs, AddedTheirs, DeletedOurs, DeletedTheirs, Conflict
}

export interface MergeSummary {
  base_file: string
  ours_file: string
  theirs_file: string
  stats: MergeStats
  conflicts: ConflictInfo[]
  changes: ElementChangeInfo[]
  ours_full_content: string
  theirs_full_content: string
  diff_svg: string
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
