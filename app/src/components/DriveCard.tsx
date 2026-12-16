import { Check } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { Card } from '@/components/ui/Card';
import { formatBytes } from '@/lib/format';
import type { DriveInfo } from '@/types/generated';
import { cn } from '@/lib/utils';

interface DriveCardProps {
  drive: DriveInfo;
  selected?: boolean;
  onClick?: () => void;
}

export function DriveCard({ drive, selected = false, onClick }: DriveCardProps) {
  const { t } = useTranslation();
  const used = Math.max(0, drive.total - drive.free);
  const usedPct = drive.total > 0 ? Math.round((used / drive.total) * 100) : 0;

  const ringColor =
    usedPct > 95
      ? 'var(--notrec)'
      : usedPct > 85
        ? 'var(--review)'
        : 'var(--brand)';

  return (
    <Card
      onClick={onClick}
      className={cn(
        'relative flex items-center gap-4 transition-all duration-150',
        onClick && 'cursor-pointer hover:border-brand/50',
        selected ? 'border-brand ring-1 ring-brand/40 bg-brand/[0.04]' : 'opacity-85 hover:opacity-100'
      )}
    >
      <div
        className="w-[72px] h-[72px] rounded-full grid place-items-center shrink-0"
        style={{
          background: `conic-gradient(${ringColor} 0 ${usedPct}%, var(--surface-2) 0)`,
        }}
      >
        <span className="w-[56px] h-[56px] rounded-full bg-surface grid place-items-center font-bold text-[13px] tabular-nums">
          {usedPct}%
        </span>
      </div>

      <div className="min-w-0 flex-1">
        <div className="flex items-start justify-between gap-2">
          <div className="min-w-0">
            <b className="text-sm font-semibold truncate block">
              {drive.letter} {drive.label}
            </b>
            <span className="text-xs text-muted whitespace-nowrap">
              {drive.kind} · {drive.fs}
            </span>
          </div>

          <span
            className={cn(
              'inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-[11px] font-medium shrink-0',
              selected
                ? 'bg-brand/15 text-brand border border-brand/40'
                : 'bg-surface-2 text-muted border border-border'
            )}
          >
            {selected ? <Check className="w-3 h-3" /> : null}
            {selected ? t('dashboard.driveSelected') : t('dashboard.driveClickToSelect')}
          </span>
        </div>

        <div className="text-xs text-muted mt-1">
          {t('dashboard.usedOf', {
            used: formatBytes(used),
            total: formatBytes(drive.total),
          })}
        </div>
        <div
          className={cn(
            'text-xs mt-1 font-medium',
            usedPct > 85 ? 'text-review' : 'text-safe'
          )}
        >
          {usedPct > 85
            ? t('dashboard.gettingFull', { free: formatBytes(drive.free) })
            : t('dashboard.freeSpace', { free: formatBytes(drive.free) })}
        </div>
      </div>
    </Card>
  );
}
