import type { InstalledApp } from '@/types/generated';

const DAY = 86_400_000;
export const RECENT_DAYS = 30;
export const UNUSED_DAYS = 90;

/** How actively an app is used, from what Windows recorded. */
export type UsageStatus = 'running' | 'recent' | 'idle' | 'unused' | 'unknown';

export function usageStatus(
  app: Pick<InstalledApp, 'running' | 'last_used_ms'>,
  now: number = Date.now()
): UsageStatus {
  if (app.running) return 'running';
  if (app.last_used_ms === null || !Number.isFinite(app.last_used_ms)) return 'unknown';
  const days = (now - app.last_used_ms) / DAY;
  if (days <= RECENT_DAYS) return 'recent';
  if (days <= UNUSED_DAYS) return 'idle';
  return 'unused';
}

export type AppFilter = 'all' | 'running' | 'unused' | 'unknown' | 'large';
export type AppSort = 'size' | 'name' | 'lastUsed' | 'installed';

export const LARGE_APP_BYTES = 1024 * 1024 * 1024;

export function filterApps(
  apps: InstalledApp[],
  filter: AppFilter,
  query: string,
  now: number = Date.now()
): InstalledApp[] {
  const q = query.trim().toLowerCase();
  return apps.filter((a) => {
    if (q && !`${a.name} ${a.publisher ?? ''}`.toLowerCase().includes(q)) return false;
    switch (filter) {
      case 'running':
        return a.running;
      case 'unused':
        return usageStatus(a, now) === 'unused';
      case 'unknown':
        return usageStatus(a, now) === 'unknown';
      case 'large':
        return a.size_bytes >= LARGE_APP_BYTES;
      default:
        return true;
    }
  });
}

export function sortApps(apps: InstalledApp[], sort: AppSort): InstalledApp[] {
  const out = [...apps];
  if (sort === 'name') {
    out.sort((a, b) => a.name.localeCompare(b.name));
  } else if (sort === 'installed') {
    // Newest installed first, unknown dates at the end.
    out.sort((a, b) => {
      const ta = a.install_date_ms ?? Number.NEGATIVE_INFINITY;
      const tb = b.install_date_ms ?? Number.NEGATIVE_INFINITY;
      return tb - ta;
    });
  } else if (sort === 'lastUsed') {
    // Oldest use first (the best removal candidates), unknown at the end.
    out.sort((a, b) => {
      const ta = a.running ? Number.MAX_SAFE_INTEGER : (a.last_used_ms ?? Number.POSITIVE_INFINITY);
      const tb = b.running ? Number.MAX_SAFE_INTEGER : (b.last_used_ms ?? Number.POSITIVE_INFINITY);
      return ta - tb;
    });
  } else {
    out.sort((a, b) => b.size_bytes - a.size_bytes);
  }
  return out;
}
