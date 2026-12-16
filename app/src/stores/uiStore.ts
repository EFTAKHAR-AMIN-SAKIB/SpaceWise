import { create } from 'zustand';
import type { Safety, ScanItem } from '@/types/models';

export interface DrawerContent {
  title: string;
  safety: Safety;
  why: string;
  impact: string;
  undo: string;
  path: string;
  sizeOnDisk: number;
  command?: string;
  scanId?: string;
  itemId?: number;
}

export interface OverrideTarget {
  title: string;
  impact: string;
  undo: string;
  runningApp?: string;
  cloudSynced?: boolean;
  items: ScanItem[];
}

interface UiState {
  drawerContent: DrawerContent | null;
  overrideTarget: OverrideTarget | null;
  reviewDialogOpen: boolean;
  scanModalOpen: boolean;
  openDrawer: (content: DrawerContent) => void;
  closeDrawer: () => void;
  openOverride: (target: OverrideTarget) => void;
  closeOverride: () => void;
  setReviewDialogOpen: (open: boolean) => void;
  setScanModalOpen: (open: boolean) => void;
}

export const useUiStore = create<UiState>((set) => ({
  drawerContent: null,
  overrideTarget: null,
  reviewDialogOpen: false,
  scanModalOpen: false,
  openDrawer: (drawerContent) => set({ drawerContent }),
  closeDrawer: () => set({ drawerContent: null }),
  openOverride: (overrideTarget) => set({ overrideTarget }),
  closeOverride: () => set({ overrideTarget: null }),
  setReviewDialogOpen: (reviewDialogOpen) => set({ reviewDialogOpen }),
  setScanModalOpen: (scanModalOpen) => set({ scanModalOpen }),
}));
