export type Safety = 'safe' | 'rebuildable' | 'review' | 'not_recommended' | 'locked';

export type Category =
  | 'SystemJunk'
  | 'BrowserCache'
  | 'AppCache'
  | 'AiTools'
  | 'DevCache'
  | 'DevArtifacts'
  | 'Screenshots'
  | 'Downloads'
  | 'Videos'
  | 'Photos'
  | 'Audio'
  | 'Documents'
  | 'Archives'
  | 'Installers'
  | 'DiskImages'
  | 'VirtualDisks'
  | 'Other';

export type GitState = 'synced' | 'uncommitted' | 'unpushed' | 'no_remote' | 'not_git' | 'unknown';

export interface DriveInfo {
  letter: string;
  label: string;
  kind: 'SSD' | 'HDD' | 'Removable' | 'Network';
  fs: string;
  total: number;
  free: number;
}

export interface ItemFlags {
  cloudSynced: boolean;
  cloudPlaceholder: boolean;
  requiresAdmin: boolean;
  appRunning?: string;
  inProject?: number;
  locked: boolean;
  reparsePoint: boolean;
}

export interface ScanItem {
  id: number;
  path: string;
  name: string;
  isDir: boolean;
  size: number;
  sizeOnDisk: number;
  fileCount: number;
  modified: number;
  accessed: number;
  safety: Safety;
  category: Category;
  ruleId?: string;
  flags: ItemFlags;
}

export interface RuleGroup {
  ruleId: string;
  title: string;
  subtitle: string;
  icon: string;
  safety: Safety;
  category: Category;
  itemCount: number;
  totalOnDisk: number;
  why: string;
  impact: string;
  undo: string;
  closeApps: string[];
  command?: string;
  requiresAdmin: boolean;
  items: ScanItem[];
}

export interface ProjectArtifact {
  itemId: number;
  folderName: string;
  path: string;
  sizeOnDisk: number;
  modified: number;
}

export interface Project {
  id: number;
  root: string;
  name: string;
  stacks: string[];
  total: number;
  rebuildable: number;
  lastActivity: number;
  git: GitState;
  artifactItemIds: number[];
  artifacts: ProjectArtifact[];
}

export interface AiToolBucket {
  itemId: number;
  label: string;
  safety: Safety;
  sizeOnDisk: number;
  note?: string;
  path: string;
}

export interface AiToolCardData {
  id: string;
  name: string;
  initial: string;
  accentColor: string;
  running: boolean;
  subtitle?: string;
  total: number;
  commandTip?: string;
  buckets: AiToolBucket[];
}

export interface CategoryTileData {
  id: Category | 'LargeFiles' | 'Duplicates';
  labelKey: string;
  bytes: number;
  count: number;
  countSuffix?: string;
  color: string;
  route: string;
}

export interface SpaceHog {
  name: string;
  path: string;
  bytes: number;
  safety: Safety;
}

export interface ExplorerNode {
  id: number;
  name: string;
  path: string;
  sizeOnDisk: number;
  fileCount: number;
  safety: Safety;
  locked?: boolean;
  tooltip?: string;
  children?: ExplorerNode[];
}

export interface DuplicateCopy {
  itemId: number;
  name: string;
  path: string;
  modified: number;
}

export interface DuplicateGroup {
  id: string;
  hashPreview: string;
  sizeEach: number;
  copies: DuplicateCopy[];
}

export interface HistoryItemRecord {
  path: string;
  sizeOnDisk: number;
  safety: Safety;
  status: 'cleaned' | 'skipped';
  reason?: string;
}

export interface HistoryRun {
  id: string;
  timestamp: number;
  itemCount: number;
  totalBytes: number;
  method: 'recycle' | 'permanent_safe_only';
  items: HistoryItemRecord[];
}
