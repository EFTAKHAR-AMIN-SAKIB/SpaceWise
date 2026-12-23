const UNITS = ['B', 'KB', 'MB', 'GB', 'TB'] as const;

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) {
    return '0 B';
  }
  let value = bytes;
  let unitIndex = 0;
  while (value >= 1024 && unitIndex < UNITS.length - 1) {
    value /= 1024;
    unitIndex += 1;
  }
  const decimals = unitIndex === 0 ? 0 : value >= 100 ? 0 : 1;
  return `${value.toFixed(decimals)} ${UNITS[unitIndex]}`;
}

export function formatCount(count: number, lang: 'en' | 'bn' = 'en'): string {
  return new Intl.NumberFormat(lang === 'bn' ? 'bn-BD' : 'en-US').format(count);
}

export function formatRelativeTime(timestampMs: number, lang: 'en' | 'bn' = 'en'): string {
  if (!Number.isFinite(timestampMs) || timestampMs <= 0) return '—';
  const diffMs = Math.max(0, Date.now() - timestampMs);
  const minutes = Math.floor(diffMs / 60_000);
  const hours = Math.floor(diffMs / 3_600_000);
  const days = Math.floor(diffMs / 86_400_000);
  const months = Math.floor(days / 30);
  const years = Math.floor(days / 365);

  if (lang === 'bn') {
    if (minutes < 1) return 'এইমাত্র';
    if (hours < 24) return minutes < 60 ? `${minutes} মিনিট আগে` : `${hours} ঘণ্টা আগে`;
    if (days === 0) return 'আজ';
    if (days === 1) return 'গতকাল';
    if (days < 30) return `${days} দিন আগে`;
    if (months < 12) return `${months} মাস আগে`;
    return `${years} বছর আগে`;
  }

  if (minutes < 1) return 'just now';
  if (minutes < 60) return `${minutes} min ago`;
  if (hours < 24) return hours === 1 ? '1 hour ago' : `${hours} hours ago`;
  if (days === 1) return 'yesterday';
  if (days < 30) return `${days} days ago`;
  if (months === 1) return '1 month ago';
  if (months < 12) return `${months} months ago`;
  if (years === 1) return '1 year ago';
  return `${years} years ago`;
}

/** Install dates from Windows are often a calendar day without a time (stored as UTC midnight). */
function isCalendarDay(ms: number): boolean {
  return ms % 86_400_000 === 0;
}

/** Shows a calendar day as that same day in every time zone. */
export function formatDay(ms: number, lang: 'en' | 'bn' = 'en'): string {
  if (!Number.isFinite(ms) || ms <= 0) return '—';
  return new Intl.DateTimeFormat(lang === 'bn' ? 'bn-BD' : 'en-GB', {
    dateStyle: 'medium',
    ...(isCalendarDay(ms) ? { timeZone: 'UTC' } : {}),
  }).format(new Date(ms));
}

/** Like formatRelativeTime but in whole days: never "8 hours ago" for a date without a time. */
export function formatRelativeDay(ms: number, lang: 'en' | 'bn' = 'en'): string {
  if (!Number.isFinite(ms) || ms <= 0) return '—';
  const localDay = (d: Date) => Date.UTC(d.getFullYear(), d.getMonth(), d.getDate()) / 86_400_000;
  const today = localDay(new Date());
  const days = today - (isCalendarDay(ms) ? ms / 86_400_000 : localDay(new Date(ms)));
  if (days <= 0) return lang === 'bn' ? 'আজ' : 'today';
  return formatRelativeTime(Date.now() - days * 86_400_000, lang);
}

export function truncateMiddle(input: string, maxLength = 52): string {
  if (input.length <= maxLength) {
    return input;
  }
  const keep = Math.max(8, Math.floor((maxLength - 3) / 2));
  return `${input.slice(0, keep)}...${input.slice(input.length - keep)}`;
}

export function formatDateTime(timestampMs: number, lang: 'en' | 'bn' = 'en'): string {
  if (!Number.isFinite(timestampMs) || timestampMs <= 0) return '—';
  return new Intl.DateTimeFormat(lang === 'bn' ? 'bn-BD' : 'en-GB', {
    dateStyle: 'medium',
    timeStyle: 'short',
  }).format(new Date(timestampMs));
}

export function formatDate(timestampMs: number, lang: 'en' | 'bn' = 'en'): string {
  if (!Number.isFinite(timestampMs) || timestampMs <= 0) return '—';
  return new Intl.DateTimeFormat(lang === 'bn' ? 'bn-BD' : 'en-GB', { dateStyle: 'medium' }).format(
    new Date(timestampMs)
  );
}
