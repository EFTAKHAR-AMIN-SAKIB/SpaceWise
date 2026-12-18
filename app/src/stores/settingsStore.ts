import { create } from 'zustand';
import i18n from '@/i18n';
import { isTauriRuntime, saveSettings } from '@/lib/api';
import type { AppSettings } from '@/types/generated';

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
  isAdmin: boolean;
  setTheme: (theme: ThemeMode) => void;
  toggleTheme: () => void;
  setLanguage: (lang: Language) => void;
  toggleLanguage: () => void;
  toggleDrive: (letter: string) => void;
  selectAllDrives: (letters: string[]) => void;
  setPermanentDeleteSafe: (val: boolean) => void;
  setLargeFileMinMb: (mb: number) => void;
  setOldFileDays: (days: number) => void;
  addExcludedFolder: (folder: string) => void;
  removeExcludedFolder: (folder: string) => void;
  setRuntimeInfo: (info: { version: string; sandboxMode: boolean }) => void;
  setIsAdmin: (val: boolean) => void;
  hydrateSettings: (settings: AppSettings) => void;
}

function applyThemeClass(theme: ThemeMode): void {
  if (typeof document === 'undefined') return;
  const root = document.documentElement;
  root.classList.remove('dark', 'light');
  root.classList.add(theme);
}

function persistState(state: SettingsState): void {
  if (!isTauriRuntime()) return;
  void saveSettings({
    language: state.language,
    theme: state.theme,
    large_file_min_mb: state.largeFileMinMb,
    old_file_days: state.oldFileDays,
    permanent_delete_safe: state.permanentDeleteSafe,
    excluded_folders: state.excludedFolders,
  }).catch(() => {});
}

export const useSettingsStore = create<SettingsState>((set, get) => ({
  theme: 'dark',
  language: 'en',
  selectedDrives: ['C:'],
  permanentDeleteSafe: false, // NON-NEGOTIABLE default OFF
  largeFileMinMb: 500,
  oldFileDays: 365,
  excludedFolders: [],
  sandboxMode: true,
  appVersion: '1.1.0',
  isAdmin: false,

  setTheme: (theme) => {
    applyThemeClass(theme);
    set({ theme });
    persistState(get());
  },

  toggleTheme: () => {
    const next: ThemeMode = get().theme === 'dark' ? 'light' : 'dark';
    applyThemeClass(next);
    set({ theme: next });
    persistState(get());
  },

  setLanguage: (language) => {
    void i18n.changeLanguage(language);
    set({ language });
    persistState(get());
  },

  toggleLanguage: () => {
    const next: Language = get().language === 'en' ? 'bn' : 'en';
    void i18n.changeLanguage(next);
    set({ language: next });
    persistState(get());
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

  selectAllDrives: (letters) => {
    if (letters.length === 0) return;
    set({ selectedDrives: letters });
  },

  setPermanentDeleteSafe: (permanentDeleteSafe) => {
    set({ permanentDeleteSafe });
    persistState(get());
  },
  setLargeFileMinMb: (largeFileMinMb) => {
    set({ largeFileMinMb: Math.max(10, largeFileMinMb) });
    persistState(get());
  },
  setOldFileDays: (oldFileDays) => {
    set({ oldFileDays: Math.max(30, oldFileDays) });
    persistState(get());
  },

  addExcludedFolder: (folder) => {
    const trimmed = folder.trim();
    if (!trimmed) return;
    const exists = get().excludedFolders.some(
      (f) => f.toLowerCase() === trimmed.toLowerCase()
    );
    if (!exists) {
      set({ excludedFolders: [...get().excludedFolders, trimmed] });
      persistState(get());
    }
  },

  removeExcludedFolder: (folder) => {
    set({
      excludedFolders: get().excludedFolders.filter((f) => f !== folder),
    });
    persistState(get());
  },

  setRuntimeInfo: ({ version, sandboxMode }) =>
    set({ appVersion: version, sandboxMode }),

  setIsAdmin: (isAdmin) => set({ isAdmin }),

  hydrateSettings: (settings) => {
    const theme: ThemeMode = settings.theme === 'light' ? 'light' : 'dark';
    const language: Language = settings.language === 'bn' ? 'bn' : 'en';
    applyThemeClass(theme);
    void i18n.changeLanguage(language);
    set({
      theme,
      language,
      largeFileMinMb: Math.max(10, settings.large_file_min_mb),
      oldFileDays: Math.max(30, settings.old_file_days),
      permanentDeleteSafe: settings.permanent_delete_safe,
      excludedFolders: settings.excluded_folders,
    });
  },
}));
