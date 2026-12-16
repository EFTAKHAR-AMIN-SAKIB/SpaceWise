import { invoke } from '@tauri-apps/api/core';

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
