import { beforeEach, describe, expect, it } from 'vitest';
import { computeSelectionStats, useSelectionStore } from '@/stores/selectionStore';

describe('selectionStore safety & math', () => {
  beforeEach(() => {
    useSelectionStore.getState().clearSelection();
  });

  it('starts empty with nothing pre-selected', () => {
    const state = useSelectionStore.getState();
    expect(Object.keys(state.selectedItems)).toHaveLength(0);
    expect(Object.keys(state.confirmedOverrides)).toHaveLength(0);
  });

  it('refuses locked items and unconfirmed not_recommended items', () => {
    const store = useSelectionStore.getState();
    store.toggleItem({
      id: 1,
      name: 'kernel32.dll',
      path: 'C:\\Windows\\System32\\kernel32.dll',
      sizeOnDisk: 1024,
      safety: 'locked',
    });
    store.toggleItem({
      id: 2,
      name: 'antigravity brain',
      path: 'C:\\Users\\Rahim\\.gemini\\antigravity\\brain',
      sizeOnDisk: 2048,
      safety: 'not_recommended',
    });
    expect(Object.keys(useSelectionStore.getState().selectedItems)).toHaveLength(0);
  });

  it('allows not_recommended only via confirmOverrideAndSelect and computes totals', () => {
    const store = useSelectionStore.getState();
    store.toggleItem({
      id: 10,
      name: 'Chrome Cache',
      path: 'C:\\Temp\\Cache',
      sizeOnDisk: 1_000_000,
      safety: 'safe',
    });
    store.toggleItem({
      id: 11,
      name: 'node_modules',
      path: 'D:\\Projects\\app\\node_modules',
      sizeOnDisk: 2_000_000,
      safety: 'rebuildable',
    });
    store.confirmOverrideAndSelect([
      {
        id: 12,
        name: 'brain',
        path: 'C:\\Users\\Rahim\\.gemini\\antigravity\\brain',
        sizeOnDisk: 500_000,
        safety: 'not_recommended',
      },
    ]);

    const next = useSelectionStore.getState();
    const stats = computeSelectionStats(next.selectedItems, next.confirmedOverrides);
    expect(stats.count).toBe(3);
    expect(stats.totalBytes).toBe(3_500_000);
    expect(stats.safeBytes).toBe(1_000_000);
    expect(stats.rebuildableBytes).toBe(2_000_000);
    expect(stats.notRecBytes).toBe(500_000);
    expect(stats.overrideCount).toBe(1);

    next.clearSelection();
    expect(Object.keys(useSelectionStore.getState().selectedItems)).toHaveLength(0);
    expect(Object.keys(useSelectionStore.getState().confirmedOverrides)).toHaveLength(0);
  });
});

describe('nested selections', () => {
  it('does not double count a file that sits inside a selected folder', () => {
    const items = {
      1: { id: 1, name: 'cache', path: 'C:\\Users\\a\\AppData\\cache', sizeOnDisk: 1000, safety: 'safe' as const },
      2: { id: 2, name: 'x.tmp', path: 'C:\\Users\\a\\AppData\\cache\\x.tmp', sizeOnDisk: 400, safety: 'safe' as const },
      3: { id: 3, name: 'cache2', path: 'C:\\Users\\a\\AppData\\cache2', sizeOnDisk: 50, safety: 'safe' as const },
    };
    const stats = computeSelectionStats(items, {});
    expect(stats.count).toBe(2);
    expect(stats.totalBytes).toBe(1050);
  });
});
