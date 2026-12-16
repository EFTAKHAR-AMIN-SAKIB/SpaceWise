import { useTranslation } from 'react-i18next';
import { formatBytes } from '@/lib/format';

interface SafetyBarProps {
  safeBytes: number;
  rebuildableBytes: number;
  reviewBytes: number;
  notRecBytes: number;
  showLegend?: boolean;
  heightClass?: string;
}

export function SafetyBar({
  safeBytes,
  rebuildableBytes,
  reviewBytes,
  notRecBytes,
  showLegend = true,
  heightClass = 'h-3',
}: SafetyBarProps) {
  const { t } = useTranslation();
  const total = Math.max(1, safeBytes + rebuildableBytes + reviewBytes + notRecBytes);
  const pct = (val: number) => `${Math.max(val > 0 ? 3 : 0, (val / total) * 100)}%`;

  return (
    <div>
      <div className={`flex ${heightClass} rounded-full overflow-hidden bg-surface-2 my-3`}>
        <div style={{ width: pct(safeBytes), backgroundColor: 'var(--safe)' }} />
        <div style={{ width: pct(rebuildableBytes), backgroundColor: 'var(--rebuildable)' }} />
        <div style={{ width: pct(reviewBytes), backgroundColor: 'var(--review)' }} />
        <div style={{ width: pct(notRecBytes), backgroundColor: 'var(--notrec)', opacity: 0.6 }} />
      </div>

      {showLegend ? (
        <div className="flex flex-wrap gap-x-4 gap-y-1.5 text-xs text-muted">
          <span className="inline-flex items-center gap-1.5">
            <span className="w-2 h-2 rounded-full bg-safe" />
            {t('dashboard.legendSafe')} {formatBytes(safeBytes)}
          </span>
          <span className="inline-flex items-center gap-1.5">
            <span className="w-2 h-2 rounded-full bg-rebuildable" />
            {t('dashboard.legendRebuildable')} {formatBytes(rebuildableBytes)}
          </span>
          <span className="inline-flex items-center gap-1.5">
            <span className="w-2 h-2 rounded-full bg-review" />
            {t('dashboard.legendReview')} {formatBytes(reviewBytes)}
          </span>
          <span className="inline-flex items-center gap-1.5">
            <span className="w-2 h-2 rounded-full bg-notrec" />
            {t('dashboard.legendNotRec')} {formatBytes(notRecBytes)}
          </span>
        </div>
      ) : null}
    </div>
  );
}
