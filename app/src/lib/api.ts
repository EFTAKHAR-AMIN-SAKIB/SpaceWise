import { invoke } from '@tauri-apps/api/core';
import { MOCK_DRIVES } from '@/data/mockData';
import type {
  AiToolSummary,
  AppSettings,
  CleanMode,
  CleanResult,
  CommandRunResult,
  DriveInfo,
  DuplicateGroupDto,
  HistoryRunDto,
  Item,
  ItemsFilter,
  ItemsPage,
  PreflightReport,
  Project,
  RecycleBinInfo,
  RuleGroup,
  Safety,
  ScanGrowth,
  ScanMode,
  ScanSummary,
  TreeNodeDto,
} from '@/types/generated';

export interface AppInfo {
  version: string;
  sandbox_mode: boolean;
}

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && window.__TAURI_INTERNALS__ !== undefined;
}

export async function getAppInfo(): Promise<AppInfo> {
  if (!isTauriRuntime()) {
    return { version: '1.2.0', sandbox_mode: true };
  }
  return invoke<AppInfo>('get_app_info');
}

export async function listDrives(): Promise<DriveInfo[]> {
  if (!isTauriRuntime()) {
    return MOCK_DRIVES;
  }
  return invoke<DriveInfo[]>('list_drives');
}

export async function startScan(mode: ScanMode, roots: string[]): Promise<string> {
  return invoke<string>('start_scan', { mode, roots });
}

export async function cancelScan(scanId: string): Promise<void> {
  return invoke<void>('cancel_scan', { scanId });
}

export async function scanSandbox(): Promise<string> {
  return invoke<string>('scan_sandbox');
}

export async function getSummary(scanId: string): Promise<ScanSummary> {
  return invoke<ScanSummary>('get_summary', { scanId });
}

export async function getTreeChildren(
  scanId: string,
  nodeId: number | null
): Promise<TreeNodeDto[]> {
  return invoke<TreeNodeDto[]>('get_tree_children', { scanId, nodeId });
}

export async function getItems(
  scanId: string,
  filter: ItemsFilter,
  sort: string | null,
  page: number,
  pageSize: number
): Promise<ItemsPage> {
  return invoke<ItemsPage>('get_items', {
    scanId,
    filter,
    sort,
    page,
    pageSize,
  });
}

/** An ItemsFilter with every field empty; spread and override what you need. */
export const EMPTY_FILTER: ItemsFilter = {
  rule_id: null,
  category: null,
  safety: null,
  min_size: null,
  older_than_days: null,
  path_prefix: null,
  search: null,
};

/**
 * Fetches every item matching a filter (page by page, capped for safety) so
 * helpers like "Select all Safe" really select everything they promise.
 */
export async function getAllItems(
  scanId: string,
  filter: Partial<ItemsFilter>,
  maxItems = 20_000
): Promise<Item[]> {
  const pageSize = 500;
  const all: Item[] = [];
  for (let page = 0; all.length < maxItems; page += 1) {
    const res = await getItems(scanId, { ...EMPTY_FILTER, ...filter }, 'size_desc', page, pageSize);
    all.push(...res.items);
    if (res.items.length < pageSize || all.length >= res.total) break;
  }
  return all;
}

export async function openInExplorer(scanId: string, itemId: number): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>('open_in_explorer', { scanId, itemId });
}

export async function getRuleGroups(
  scanId: string,
  safety: Safety | null
): Promise<RuleGroup[]> {
  return invoke<RuleGroup[]>('get_rule_groups', { scanId, safety });
}

export async function getProjects(scanId: string): Promise<Project[]> {
  return invoke<Project[]>('get_projects', { scanId });
}

export async function getAiTools(scanId: string): Promise<AiToolSummary[]> {
  return invoke<AiToolSummary[]>('get_ai_tools', { scanId });
}

export async function preflightClean(
  scanId: string,
  itemIds: number[],
  confirmedOverrides: number[]
): Promise<PreflightReport> {
  return invoke<PreflightReport>('preflight_clean', {
    scanId,
    itemIds,
    confirmedOverrides,
  });
}

export async function executeClean(planId: string, mode: CleanMode): Promise<CleanResult> {
  return invoke<CleanResult>('execute_clean', { planId, mode });
}

export async function backupItems(
  scanId: string,
  itemIds: number[],
  destFolder: string | null
): Promise<string> {
  return invoke<string>('backup_items', { scanId, itemIds, destFolder });
}

export async function runOfficialCommand(command: string): Promise<CommandRunResult> {
  return invoke<CommandRunResult>('run_official_command', { command });
}

/** Null when there is no earlier scan of the same drives to compare with. */
export async function getScanGrowth(scanId: string): Promise<ScanGrowth | null> {
  if (!isTauriRuntime()) return null;
  return invoke<ScanGrowth | null>('get_scan_growth', { scanId });
}

/** Opens the Windows folder window. Null when the user cancels. */
export async function pickFolder(): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  return invoke<string | null>('pick_folder');
}

/** Puts one cleaned item back from the Recycle Bin (by history row id). */
export async function restoreHistoryItem(itemId: number): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>('restore_history_item', { itemId });
}

export async function getHistory(): Promise<HistoryRunDto[]> {
  if (!isTauriRuntime()) return [];
  return invoke<HistoryRunDto[]>('get_history');
}

export async function getRecycleBinInfo(): Promise<RecycleBinInfo> {
  if (!isTauriRuntime()) return { size_bytes: 0, item_count: 0 };
  return invoke<RecycleBinInfo>('get_recycle_bin_info');
}

export async function emptyRecycleBin(): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>('empty_recycle_bin');
}

export async function openRecycleBin(): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>('open_recycle_bin');
}

export async function findDuplicates(
  scanId: string,
  minSize: number | null
): Promise<DuplicateGroupDto[]> {
  return invoke<DuplicateGroupDto[]>('find_duplicates', { scanId, minSize });
}

export async function cancelDuplicates(scanId: string): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>('cancel_duplicates', { scanId });
}

export async function getSettings(): Promise<AppSettings> {
  if (!isTauriRuntime()) {
    return {
      language: 'en',
      theme: 'dark',
      large_file_min_mb: 500,
      old_file_days: 365,
      permanent_delete_safe: false,
      excluded_folders: [],
    };
  }
  return invoke<AppSettings>('get_settings');
}

export async function saveSettings(settings: AppSettings): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>('save_settings', { settings });
}

export async function isAdmin(): Promise<boolean> {
  if (!isTauriRuntime()) return false;
  return invoke<boolean>('is_admin');
}

export async function relaunchAsAdmin(): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>('relaunch_as_admin');
}

const CLOSABLE_APP_NAMES = new Set([
  'chrome',
  'google chrome',
  'msedge',
  'edge',
  'microsoft edge',
  'firefox',
  'mozilla firefox',
  'brave',
  'brave browser',
  'opera',
  'discord',
  'slack',
  'spotify',
  'code',
  'vscode',
  'vs code',
  'visual studio code',
  'cursor',
  'ollama',
  'ollama app',
  'docker',
  'docker desktop',
  'steam',
  'telegram',
  'telegram desktop',
  'notion',
  'postman',
  'teams',
  'ms-teams',
  'microsoft teams',
  'zoom',
]);

export function isAutoClosableApp(appName: string): boolean {
  const norm = appName.trim().toLowerCase().replace(/\.exe$/i, '');
  return CLOSABLE_APP_NAMES.has(norm);
}

const KNOWN_APP_MATCHERS: [RegExp, string][] = [
  [/chrome/i, 'Google Chrome'],
  [/msedge|edge/i, 'Microsoft Edge'],
  [/firefox/i, 'Firefox'],
  [/brave/i, 'Brave'],
  [/opera/i, 'Opera'],
  [/discord/i, 'Discord'],
  [/slack/i, 'Slack'],
  [/spotify/i, 'Spotify'],
  [/cursor/i, 'Cursor'],
  [/ollama/i, 'Ollama'],
  [/docker/i, 'Docker Desktop'],
  [/steam/i, 'Steam'],
  [/telegram/i, 'Telegram'],
  [/notion/i, 'Notion'],
  [/postman/i, 'Postman'],
  [/teams/i, 'Microsoft Teams'],
  [/zoom/i, 'Zoom'],
  [/\\code\\|vscode|visual studio code/i, 'VS Code'],
];

export function detectClosableAppFromText(text: string): string | null {
  for (const [regex, displayName] of KNOWN_APP_MATCHERS) {
    if (regex.test(text)) return displayName;
  }
  return null;
}

export async function closeApp(appName: string): Promise<string> {
  if (!isTauriRuntime()) return `Closed ${appName}`;
  return invoke<string>('close_app', { appName });
}
