import { describe, expect, it } from 'vitest';
import { formatBytes, formatRelativeTime, truncateMiddle } from '@/lib/format';

describe('format helpers', () => {
  it('formats byte sizes cleanly', () => {
    expect(formatBytes(0)).toBe('0 B');
    expect(formatBytes(512)).toBe('512 B');
    expect(formatBytes(1024)).toBe('1.0 KB');
    expect(formatBytes(1536 * 1024)).toBe('1.5 MB');
    expect(formatBytes(12.4 * 1024 * 1024 * 1024)).toBe('12.4 GB');
  });

  it('truncates long paths in the middle', () => {
    const longPath = 'C:\\Users\\Rahim\\AppData\\Local\\Google\\Chrome\\User Data\\Default\\Cache';
    const short = truncateMiddle(longPath, 32);
    expect(short.length).toBeLessThanOrEqual(32);
    expect(short).toContain('...');
    expect(truncateMiddle('short.txt', 32)).toBe('short.txt');
  });

  it('formats relative time in English and Bangla', () => {
    const threeDaysAgo = Date.now() - 3 * 86_400_000;
    expect(formatRelativeTime(threeDaysAgo, 'en')).toBe('3 days ago');
    expect(formatRelativeTime(threeDaysAgo, 'bn')).toBe('3 দিন আগে');
  });
});
