import { create } from 'zustand';
import { getAppIcons, listInstalledApps, measureInstalledApps } from '@/lib/appsApi';
import type { InstalledApp } from '@/types/generated';

interface AppsStoreState {
  apps: InstalledApp[];
  loaded: boolean;
  loading: boolean;
  measuring: boolean;
  /** Real app icons (PNG data URLs) by app id; missing = letter avatar. */
  icons: Record<string, string>;
  error: string | null;
  /** Bumped on every load so a late "measure" result for an old list is ignored. */
  generation: number;
  load: () => Promise<void>;
}

function errorText(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

export const useAppsStore = create<AppsStoreState>((set, get) => ({
  apps: [],
  loaded: false,
  loading: false,
  measuring: false,
  icons: {},
  error: null,
  generation: 0,

  load: async () => {
    if (get().loading) return;
    const generation = get().generation + 1;
    set({ loading: true, error: null, generation });
    try {
      const apps = await listInstalledApps();
      if (get().generation !== generation) return;
      set({ apps, loaded: true, loading: false, measuring: true });
    } catch (err) {
      set({ loading: false, error: errorText(err) });
      return;
    }

    // Icons load alongside the size pass (independent; failures keep the letter avatars).
    void getAppIcons()
      .then((icons) => {
        if (get().generation === generation) set({ icons: { ...get().icons, ...icons } });
      })
      .catch(() => {});

    // Second, slower pass: real folder sizes and extra usage data.
    try {
      const measured = await measureInstalledApps();
      if (get().generation !== generation) return;
      const byId = new Map(measured.map((m) => [m.id, m]));
      set({
        apps: get().apps.map((a) => {
          const m = byId.get(a.id);
          if (!m) return a;
          return {
            ...a,
            size_bytes: m.size_bytes,
            size_source: m.size_source,
            last_used_ms:
              a.last_used_ms === null ? m.last_used_ms : Math.max(a.last_used_ms, m.last_used_ms ?? 0),
          };
        }),
        measuring: false,
      });
    } catch {
      if (get().generation === generation) set({ measuring: false });
    }
  },
}));
