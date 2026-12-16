import { create } from 'zustand';
import type { Safety, ScanItem } from '@/types/models';

export interface SelectedItemEntry {
  id: number;
  name: string;
  path: string;
  sizeOnDisk: number;
  safety: Safety;
}

interface SelectionState {
  selectedItems: Record<number, SelectedItemEntry>;
  confirmedOverrides: Record<number, boolean>;
  toggleItem: (item: SelectedItemEntry) => void;
  selectItems: (items: SelectedItemEntry[]) => void;
  deselectItems: (ids: number[]) => void;
  toggleGroup: (items: ScanItem[]) => void;
  confirmOverrideAndSelect: (items: SelectedItemEntry[]) => void;
  clearSelection: () => void;
}

export const useSelectionStore = create<SelectionState>((set, get) => ({
  // NON-NEGOTIABLE: nothing is ever pre-selected
  selectedItems: {},
  confirmedOverrides: {},

  toggleItem: (item) => {
    if (item.safety === 'locked') return;
    const current = { ...get().selectedItems };
    if (current[item.id]) {
      delete current[item.id];
    } else {
      if (item.safety === 'not_recommended' && !get().confirmedOverrides[item.id]) {
        return; // must go through OverrideDialog
      }
      current[item.id] = item;
    }
    set({ selectedItems: current });
  },

  selectItems: (items) => {
    const current = { ...get().selectedItems };
    const overrides = get().confirmedOverrides;
    for (const item of items) {
      if (item.safety === 'locked') continue;
      if (item.safety === 'not_recommended' && !overrides[item.id]) continue;
      current[item.id] = item;
    }
    set({ selectedItems: current });
  },

  deselectItems: (ids) => {
    const current = { ...get().selectedItems };
    for (const id of ids) {
      delete current[id];
    }
    set({ selectedItems: current });
  },

  toggleGroup: (items) => {
    const selectable = items.filter((i) => i.safety !== 'locked');
    if (selectable.length === 0) return;
    const current = { ...get().selectedItems };
    const allSelected = selectable.every((i) => Boolean(current[i.id]));
    if (allSelected) {
      for (const item of selectable) {
        delete current[item.id];
      }
    } else {
      for (const item of selectable) {
        if (item.safety === 'not_recommended' && !get().confirmedOverrides[item.id]) {
          continue;
        }
        current[item.id] = {
          id: item.id,
          name: item.name,
          path: item.path,
          sizeOnDisk: item.sizeOnDisk,
          safety: item.safety,
        };
      }
    }
    set({ selectedItems: current });
  },

  confirmOverrideAndSelect: (items) => {
    const current = { ...get().selectedItems };
    const overrides = { ...get().confirmedOverrides };
    for (const item of items) {
      if (item.safety === 'locked') continue;
      overrides[item.id] = true;
      current[item.id] = item;
    }
    set({ selectedItems: current, confirmedOverrides: overrides });
  },

  clearSelection: () => set({ selectedItems: {}, confirmedOverrides: {} }),
}));

export function computeSelectionStats(
  selectedItems: Record<number, SelectedItemEntry>,
  confirmedOverrides: Record<number, boolean>
) {
  const entries = Object.values(selectedItems);
  let totalBytes = 0;
  let safeBytes = 0;
  let rebuildableBytes = 0;
  let reviewBytes = 0;
  let notRecBytes = 0;
  let overrideCount = 0;

  for (const item of entries) {
    totalBytes += item.sizeOnDisk;
    if (item.safety === 'safe') safeBytes += item.sizeOnDisk;
    else if (item.safety === 'rebuildable') rebuildableBytes += item.sizeOnDisk;
    else if (item.safety === 'review') reviewBytes += item.sizeOnDisk;
    else if (item.safety === 'not_recommended') {
      notRecBytes += item.sizeOnDisk;
      if (confirmedOverrides[item.id]) overrideCount += 1;
    }
  }

  return {
    count: entries.length,
    totalBytes,
    safeBytes,
    rebuildableBytes,
    reviewBytes,
    notRecBytes,
    overrideCount,
    hasReview: reviewBytes > 0,
  };
}
