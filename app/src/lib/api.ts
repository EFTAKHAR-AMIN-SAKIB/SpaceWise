import { invoke } from '@tauri-apps/api/core';
import { MOCK_DRIVES } from '@/data/mockData';
import type {
  AiToolSummary,
  DriveInfo,
  ItemsFilter,
  ItemsPage,
  Project,
  RuleGroup,
  Safety,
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
    return { version: '0.1.0', sandbox_mode: true };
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

export async function scanSandbox(): Promise<string> {
  return invoke<string>('scan_sandbox');
}

export async function getProjects(scanId: string): Promise<Project[]> {
  return invoke<Project[]>('get_projects', { scanId });
}

export async function getAiTools(scanId: string): Promise<AiToolSummary[]> {
  return invoke<AiToolSummary[]>('get_ai_tools', { scanId });
}
