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
  heightClass = 'h-2.5',
}: SafetyBarProps) {
  const { t } = useTranslation();
  const segments = [
    { key: 'safe', bytes: safeBytes, color: 'var(--safe)', label: t('dashboard.legendSafe') },
    {
      key: 'rebuildable',
      bytes: rebuildableBytes,
      color: 'var(--rebuildable)',
      label: t('dashboard.legendRebuildable'),
    },
    { key: 'review', bytes: reviewBytes, color: 'var(--review)', label: t('dashboard.legendReview') },
    { key: 'notrec', bytes: notRecBytes, color: 'var(--notrec)', label: t('dashboard.legendNotRec') },
  ];
  const total = segments.reduce((sum, s) => sum + s.bytes, 0);

  return (
    <div>
      <div className={`flex gap-[3px] ${heightClass} my-3`}>
        {total === 0 ? (
          <div className="flex-1 rounded-full bg-surface-2" />
        ) : (
          segments
            .filter((s) => s.bytes > 0)
            .map((s) => (
              <div
                key={s.key}
                title={`${s.label} · ${formatBytes(s.bytes)}`}
                className="rounded-full first:rounded-l-full last:rounded-r-full"
                style={{
                  flexGrow: Math.max(s.bytes / total, 0.015),
                  flexBasis: 0,
                  backgroundColor: s.color,
                }}
              />
            ))
        )}
      </div>

      {showLegend ? (
        <div className="flex flex-wrap gap-x-5 gap-y-1.5 text-xs text-muted">
          {segments.map((s) => (
            <span key={s.key} className="inline-flex items-center gap-1.5">
              <span className="w-2 h-2 rounded-[3px]" style={{ backgroundColor: s.color }} />
              {s.label}
              <b className="font-semibold text-text tabular-nums">{formatBytes(s.bytes)}</b>
            </span>
          ))}
        </div>
      ) : null}
    </div>
  );
}
