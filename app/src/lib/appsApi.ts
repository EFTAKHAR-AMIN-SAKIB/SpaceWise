import { invoke } from '@tauri-apps/api/core';
import { MOCK_APP_DETAILS, MOCK_APPS, MOCK_LEFTOVERS } from '@/data/mockApps';
import { isTauriRuntime } from '@/lib/api';
import type {
  AppDetails,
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

/** Real app icons (PNG data URLs) by app id. Apps without a readable icon are missing. */
export async function getAppIcons(): Promise<Record<string, string>> {
  if (!isTauriRuntime()) {
    const tile = (bg: string, fg: string) =>
      `data:image/svg+xml;utf8,${encodeURIComponent(
        `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 48"><rect x="4" y="4" width="40" height="40" rx="10" fill="${bg}"/><circle cx="24" cy="24" r="10" fill="${fg}"/></svg>`
      )}`;
    const [first, second] = MOCK_APPS;
    return {
      ...(first ? { [first.id]: tile('#2563eb', '#fff') } : {}),
      ...(second ? { [second.id]: tile('#f97316', '#111') } : {}),
    };
  }
  return invoke<Record<string, string>>('get_app_icons');
}

export async function getAppDetails(appId: string): Promise<AppDetails> {
  if (!isTauriRuntime()) {
    const existing = MOCK_APP_DETAILS[appId];
    if (existing) return existing;
    const found = MOCK_APPS.find((a) => a.id === appId);
    return {
      id: appId,
      running: found?.running ?? false,
      running_processes: found?.running_processes ?? [],
      startup_items: [],
      services: [],
      privacy_access: [],
      firewall: { inbound_allow_count: 0, outbound_allow_count: 0 },
      signature_status: 'unknown',
      signature_signer: null,
      main_exe: null,
      can_inspect: Boolean(found?.install_dir),
      has_system_scope: !(found?.per_user ?? false),
      has_admin_service: false,
    };
  }
  return invoke<AppDetails>('get_app_details', { appId });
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

/** Store apps are removed by Windows itself: Settings → Apps. */
export async function openStoreAppSettings(): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>('open_store_app_settings');
}

export async function resetDemoApp(): Promise<void> {
  if (!isTauriRuntime()) {
    mockDemoUninstalled = false;
    return;
  }
  return invoke<void>('reset_demo_app');
}
