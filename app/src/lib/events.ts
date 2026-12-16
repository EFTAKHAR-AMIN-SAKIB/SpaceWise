import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { isTauriRuntime } from '@/lib/api';
import type { CleanProgress, DuplicateProgress, ScanProgress, ScanSummary } from '@/types/generated';

export interface ScanErrorEvent {
  scan_id: string;
  message: string;
}

export interface ScanEventHandlers {
  onProgress: (progress: ScanProgress) => void;
  onDone: (summary: ScanSummary) => void;
  onCancelled: (scanId: string) => void;
  onError: (err: ScanErrorEvent) => void;
}

export async function subscribeScanEvents(handlers: ScanEventHandlers): Promise<() => void> {
  if (!isTauriRuntime()) {
    return () => {};
  }

  const unlisteners: UnlistenFn[] = await Promise.all([
    listen<ScanProgress>('scan://progress', (e) => handlers.onProgress(e.payload)),
    listen<ScanSummary>('scan://done', (e) => handlers.onDone(e.payload)),
    listen<string>('scan://cancelled', (e) => handlers.onCancelled(e.payload)),
    listen<ScanErrorEvent>('scan://error', (e) => handlers.onError(e.payload)),
  ]);

  return () => {
    for (const unlisten of unlisteners) {
      unlisten();
    }
  };
}

export async function subscribeCleanProgress(
  onProgress: (progress: CleanProgress) => void
): Promise<() => void> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  const unlisten = await listen<CleanProgress>('clean://progress', (e) =>
    onProgress(e.payload)
  );
  return () => {
    unlisten();
  };
}

export async function subscribeDupProgress(
  onProgress: (progress: DuplicateProgress) => void
): Promise<() => void> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  const unlisten = await listen<DuplicateProgress>('dup://progress', (e) =>
    onProgress(e.payload)
  );
  return () => {
    unlisten();
  };
}
