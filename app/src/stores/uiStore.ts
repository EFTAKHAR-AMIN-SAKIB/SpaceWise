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

export interface ActionConfirmRequest {
  title: string;
  description: string;
  detail?: string;
  confirmLabel: string;
  danger?: boolean;
  onConfirm: () => Promise<void> | void;
}

interface UiState {
  drawerContent: DrawerContent | null;
  overrideTarget: OverrideTarget | null;
  actionConfirm: ActionConfirmRequest | null;
  reviewDialogOpen: boolean;
  scanModalOpen: boolean;
  openDrawer: (content: DrawerContent) => void;
  closeDrawer: () => void;
  openOverride: (target: OverrideTarget) => void;
  closeOverride: () => void;
  openActionConfirm: (req: ActionConfirmRequest) => void;
  closeActionConfirm: () => void;
  setReviewDialogOpen: (open: boolean) => void;
  setScanModalOpen: (open: boolean) => void;
}

export const useUiStore = create<UiState>((set) => ({
  drawerContent: null,
  overrideTarget: null,
  actionConfirm: null,
  reviewDialogOpen: false,
  scanModalOpen: false,
  openDrawer: (drawerContent) => set({ drawerContent }),
  closeDrawer: () => set({ drawerContent: null }),
  openOverride: (overrideTarget) => set({ overrideTarget }),
  closeOverride: () => set({ overrideTarget: null }),
  openActionConfirm: (actionConfirm) => set({ actionConfirm }),
  closeActionConfirm: () => set({ actionConfirm: null }),
  setReviewDialogOpen: (reviewDialogOpen) => set({ reviewDialogOpen }),
  setScanModalOpen: (scanModalOpen) => set({ scanModalOpen }),
}));
