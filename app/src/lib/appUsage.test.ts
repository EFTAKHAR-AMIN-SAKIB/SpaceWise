import { describe, expect, it } from 'vitest';
import { filterApps, sortApps, usageStatus } from '@/lib/appUsage';
import { MOCK_APPS } from '@/data/mockApps';

const DAY = 86_400_000;
const NOW = 1_800_000_000_000;

describe('usageStatus', () => {
  it('classifies running, recent, idle, unused and unknown honestly', () => {
    expect(usageStatus({ running: true, last_used_ms: null }, NOW)).toBe('running');
    expect(usageStatus({ running: false, last_used_ms: NOW - 3 * DAY }, NOW)).toBe('recent');
    expect(usageStatus({ running: false, last_used_ms: NOW - 60 * DAY }, NOW)).toBe('idle');
    expect(usageStatus({ running: false, last_used_ms: NOW - 200 * DAY }, NOW)).toBe('unused');
    // No record is NOT the same as "unused".
    expect(usageStatus({ running: false, last_used_ms: null }, NOW)).toBe('unknown');
  });
});

describe('filterApps / sortApps', () => {
  it('filters by search text and running state', () => {
    expect(filterApps(MOCK_APPS, 'all', 'chrome').map((a) => a.name)).toEqual(['Google Chrome']);
    expect(filterApps(MOCK_APPS, 'running', '').every((a) => a.running)).toBe(true);
    expect(filterApps(MOCK_APPS, 'large', '').every((a) => a.size_bytes >= 1024 ** 3)).toBe(true);
  });

  it('sorts by size (largest first) without mutating the input', () => {
    const before = MOCK_APPS.map((a) => a.id);
    const sorted = sortApps(MOCK_APPS, 'size');
    expect(sorted[0].size_bytes).toBeGreaterThanOrEqual(sorted[1].size_bytes);
    expect(MOCK_APPS.map((a) => a.id)).toEqual(before);
  });

  it('sorts by newest installed date with unknown dates last', () => {
    const sample = [
      { ...MOCK_APPS[0], id: 'old', install_date_ms: 1_600_000_000_000 },
      { ...MOCK_APPS[0], id: 'none', install_date_ms: null },
      { ...MOCK_APPS[0], id: 'new', install_date_ms: 1_750_000_000_000 },
    ];
    expect(sortApps(sample, 'installed').map((a) => a.id)).toEqual(['new', 'old', 'none']);
  });
});
