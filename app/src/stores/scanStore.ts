import { create } from 'zustand';
import {
  cancelScan as cancelScanCmd,
  getSummary as getSummaryCmd,
  isTauriRuntime,
  listDrives,
  scanSandbox as scanSandboxCmd,
  startScan as startScanCmd,
} from '@/lib/api';
import { useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';
import type { DriveInfo, ScanMode, ScanProgress, ScanSummary } from '@/types/generated';

interface ScanState {
  drives: DriveInfo[];
  drivesLoading: boolean;
  drivesError: string | null;
  scanning: boolean;
  activeScanId: string | null;
  progress: ScanProgress | null;
  summary: ScanSummary | null;
  scanRevision: number;
  scanError: string | null;
  loadDrives: () => Promise<void>;
  startScan: (mode: ScanMode, roots?: string[]) => Promise<void>;
  startSandboxScan: () => Promise<void>;
  cancelScan: () => Promise<void>;
  refreshSummary: () => Promise<void>;
  resetScan: () => void;
  handleProgress: (progress: ScanProgress) => void;
  handleDone: (summary: ScanSummary) => void;
  handleCancelled: (scanId: string) => void;
  handleError: (scanId: string, message: string) => void;
}

/** True when the summary came from the dev sandbox scan (not a real drive). */
export function isSandboxSummary(summary: ScanSummary): boolean {
  return summary.roots.some((r) => r.toLowerCase().includes('spacewise-sandbox'));
}

export const useScanStore = create<ScanState>((set, get) => ({
  drives: [],
  drivesLoading: true,
  drivesError: null,
  scanning: false,
  activeScanId: null,
  progress: null,
  summary: null,
  scanRevision: 0,
  scanError: null,

  loadDrives: async () => {
    set({ drivesLoading: true, drivesError: null });
    try {
      const drives = await listDrives();
      set({ drives, drivesLoading: false });
      if (drives.length > 0) {
        const currentSelected = useSettingsStore.getState().selectedDrives;
        const valid = currentSelected.filter((l) => drives.some((d) => d.letter === l));
        if (valid.length === 0) {
          useSettingsStore.setState({ selectedDrives: [drives[0].letter] });
        }
      }
    } catch (err) {
      set({
        drivesLoading: false,
        drivesError: err instanceof Error ? err.message : String(err),
      });
    }
  },

  startScan: async (mode, customRoots) => {
    if (!isTauriRuntime() || get().scanning) return;
    const roots =
      customRoots && customRoots.length > 0
        ? customRoots
        : useSettingsStore.getState().selectedDrives;

    set({ scanning: true, scanError: null, progress: null });
    try {
      const scanId = await startScanCmd(mode, roots);
      set({ activeScanId: scanId });
    } catch (err) {
      set({
        scanning: false,
        scanError: err instanceof Error ? err.message : String(err),
      });
    }
  },

  startSandboxScan: async () => {
    if (!isTauriRuntime() || get().scanning) return;
    set({ scanning: true, scanError: null, progress: null });
    try {
      const scanId = await scanSandboxCmd();
      set({ activeScanId: scanId });
    } catch (err) {
      set({
        scanning: false,
        scanError: err instanceof Error ? err.message : String(err),
      });
    }
  },

  cancelScan: async () => {
    const id = get().activeScanId;
    if (!id) {
      set({ scanning: false, progress: null });
      return;
    }
    try {
      await cancelScanCmd(id);
    } catch {
      // Ignore if already finished
    }
  },

  refreshSummary: async () => {
    const cur = get().summary;
    if (!cur || !isTauriRuntime()) return;
    try {
      const updated = await getSummaryCmd(cur.scan_id);
      set((s) => ({ summary: updated, scanRevision: s.scanRevision + 1 }));
      void get().loadDrives();
    } catch {
      // Ignore if scan expired
    }
  },

  resetScan: () => {
    useSelectionStore.getState().clearSelection();
    set((s) => ({
      summary: null,
      progress: null,
      scanError: null,
      scanRevision: s.scanRevision + 1,
    }));
  },

  handleProgress: (progress) => {
    if (get().activeScanId && progress.scan_id !== get().activeScanId) return;
    set({ progress });
  },

  handleDone: (summary) => {
    const active = get().activeScanId;
    if (active && summary.scan_id !== active) return;
    useSelectionStore.getState().clearSelection();
    set((s) => ({
      scanning: false,
      activeScanId: null,
      progress: null,
      summary,
      scanRevision: s.scanRevision + 1,
      scanError: null,
    }));
    void get().loadDrives();
  },

  handleCancelled: (scanId) => {
    if (get().activeScanId && scanId !== get().activeScanId) return;
    set({ scanning: false, activeScanId: null, progress: null });
  },

  handleError: (scanId, message) => {
    if (get().activeScanId && scanId !== get().activeScanId) return;
    set({ scanning: false, activeScanId: null, progress: null, scanError: message });
  },
}));
