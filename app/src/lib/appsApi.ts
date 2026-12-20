import { invoke } from '@tauri-apps/api/core';
import { MOCK_APPS, MOCK_LEFTOVERS } from '@/data/mockApps';
import { isTauriRuntime } from '@/lib/api';
import type {
  AppLeftover,
  AppMeasurement,
  InstalledApp,
  LeftoverCleanResult,
  UninstallMethod,
} from '@/types/generated';

// The UI only ever sends ids. The backend re-resolves every path and uninstall command.

/** Browser preview only: pretend the demo app was uninstalled. */
let mockDemoUninstalled = false;

export async function listInstalledApps(): Promise<InstalledApp[]> {
  if (!isTauriRuntime()) {
    return MOCK_APPS.filter((a) => !(a.is_demo && mockDemoUninstalled));
  }
  return invoke<InstalledApp[]>('list_installed_apps');
}

export async function measureInstalledApps(): Promise<AppMeasurement[]> {
  if (!isTauriRuntime()) {
    return MOCK_APPS.map((a) => ({
      id: a.id,
      size_bytes: a.size_bytes,
      size_source: a.size_source === 'unknown' ? 'unknown' : 'measured',
      last_used_ms: a.last_used_ms,
    }));
  }
  return invoke<AppMeasurement[]>('measure_installed_apps');
}

export async function closeAppProcesses(appId: string): Promise<string> {
  if (!isTauriRuntime()) return 'Closed';
  return invoke<string>('close_app_processes', { appId });
}

export async function startUninstall(appId: string, confirmed: boolean): Promise<UninstallMethod> {
  if (!isTauriRuntime()) {
    if (appId.startsWith('demo:')) mockDemoUninstalled = true;
    return appId.startsWith('demo:') ? 'demo' : 'program';
  }
  return invoke<UninstallMethod>('start_uninstall', { appId, confirmed });
}

/** True while Windows still lists the app as installed. */
export async function getUninstallStatus(appId: string): Promise<boolean> {
  if (!isTauriRuntime()) return !appId.startsWith('demo:');
  return invoke<boolean>('get_uninstall_status', { appId });
}

export async function findAppLeftovers(appId: string): Promise<AppLeftover[]> {
  if (!isTauriRuntime()) return MOCK_LEFTOVERS;
  return invoke<AppLeftover[]>('find_app_leftovers', { appId });
}

export async function deleteAppLeftovers(
  appId: string,
  leftoverIds: number[],
  overrideIds: number[]
): Promise<LeftoverCleanResult> {
  if (!isTauriRuntime()) {
    const picked = MOCK_LEFTOVERS.filter((l) => leftoverIds.includes(l.id));
    return {
      cleaned_count: picked.length,
      skipped_count: 0,
      freed_bytes: picked.reduce((s, l) => s + l.size_bytes, 0),
      outcomes: picked.map((l) => ({
        id: l.id,
        path: l.path,
        size_bytes: l.size_bytes,
        status: 'cleaned',
        reason: null,
      })),
    };
  }
  return invoke<LeftoverCleanResult>('delete_app_leftovers', { appId, leftoverIds, overrideIds });
}

export async function openAppLocation(appId: string, leftoverId: number | null): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>('open_app_location', { appId, leftoverId });
}

export async function resetDemoApp(): Promise<void> {
  if (!isTauriRuntime()) {
    mockDemoUninstalled = false;
    return;
  }
  return invoke<void>('reset_demo_app');
}
