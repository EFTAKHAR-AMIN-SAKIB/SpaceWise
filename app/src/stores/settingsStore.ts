import { create } from 'zustand';
import i18n from '@/i18n';

export type ThemeMode = 'dark' | 'light';
export type Language = 'en' | 'bn';

interface SettingsState {
  theme: ThemeMode;
  language: Language;
  selectedDrives: string[];
  permanentDeleteSafe: boolean;
  largeFileMinMb: number;
  oldFileDays: number;
  excludedFolders: string[];
  sandboxMode: boolean;
  appVersion: string;
  setTheme: (theme: ThemeMode) => void;
  toggleTheme: () => void;
  setLanguage: (lang: Language) => void;
  toggleLanguage: () => void;
  toggleDrive: (letter: string) => void;
  setPermanentDeleteSafe: (val: boolean) => void;
  setLargeFileMinMb: (mb: number) => void;
  setOldFileDays: (days: number) => void;
  addExcludedFolder: (folder: string) => void;
  removeExcludedFolder: (folder: string) => void;
  setRuntimeInfo: (info: { version: string; sandboxMode: boolean }) => void;
}

function applyThemeClass(theme: ThemeMode): void {
  if (typeof document === 'undefined') return;
  const root = document.documentElement;
  root.classList.remove('dark', 'light');
  root.classList.add(theme);
}

export const useSettingsStore = create<SettingsState>((set, get) => ({
  theme: 'dark',
  language: 'en',
  selectedDrives: ['C:'],
  permanentDeleteSafe: false, // NON-NEGOTIABLE default OFF
  largeFileMinMb: 500,
  oldFileDays: 365,
  excludedFolders: ['D:\\Important\\TaxDocs', 'C:\\Users\\Rahim\\Vault'],
  sandboxMode: true,
  appVersion: '0.1.0',

  setTheme: (theme) => {
    applyThemeClass(theme);
    set({ theme });
  },

  toggleTheme: () => {
    const next: ThemeMode = get().theme === 'dark' ? 'light' : 'dark';
    applyThemeClass(next);
    set({ theme: next });
  },

  setLanguage: (language) => {
    void i18n.changeLanguage(language);
    set({ language });
  },

  toggleLanguage: () => {
    const next: Language = get().language === 'en' ? 'bn' : 'en';
    void i18n.changeLanguage(next);
    set({ language: next });
  },

  toggleDrive: (letter) => {
    const current = get().selectedDrives;
    if (current.includes(letter)) {
      if (current.length === 1) return; // keep at least one drive selected
      set({ selectedDrives: current.filter((d) => d !== letter) });
    } else {
      set({ selectedDrives: [...current, letter] });
    }
  },

  setPermanentDeleteSafe: (permanentDeleteSafe) => set({ permanentDeleteSafe }),
  setLargeFileMinMb: (largeFileMinMb) => set({ largeFileMinMb: Math.max(10, largeFileMinMb) }),
  setOldFileDays: (oldFileDays) => set({ oldFileDays: Math.max(30, oldFileDays) }),

  addExcludedFolder: (folder) => {
    const trimmed = folder.trim();
    if (!trimmed) return;
    const exists = get().excludedFolders.some(
      (f) => f.toLowerCase() === trimmed.toLowerCase()
    );
    if (!exists) {
      set({ excludedFolders: [...get().excludedFolders, trimmed] });
    }
  },

  removeExcludedFolder: (folder) =>
    set({
      excludedFolders: get().excludedFolders.filter((f) => f !== folder),
    }),

  setRuntimeInfo: ({ version, sandboxMode }) =>
    set({ appVersion: version, sandboxMode }),
}));
