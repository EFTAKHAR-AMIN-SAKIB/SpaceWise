import { Check, HardDrive } from 'lucide-react';
import { useTranslation } from 'react-i18next';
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
  const tone = usedPct > 92 ? 'notrec' : usedPct > 82 ? 'review' : 'brand';
  const barColor = tone === 'notrec' ? 'var(--notrec)' : tone === 'review' ? 'var(--review)' : 'var(--brand)';

  return (
    <button
      type="button"
      onClick={onClick}
      aria-pressed={selected}
      className={cn(
        'relative w-full text-left rounded-card border p-4 transition-[border-color,background-color,transform] duration-150',
        selected
          ? 'border-brand/60 bg-brand/[0.05] shadow-[inset_0_0_0_1px_rgb(var(--brand-rgb)/0.35)]'
          : 'border-border bg-surface hover:border-[var(--border-strong)] hover:-translate-y-px'
      )}
    >
      <div className="flex items-start gap-3">
        <div
          className={cn(
            'w-10 h-10 rounded-[11px] grid place-items-center shrink-0 border',
            selected ? 'bg-brand/12 border-brand/30 text-brand' : 'bg-surface-2 border-border text-muted'
          )}
        >
          <HardDrive className="w-[18px] h-[18px]" strokeWidth={1.8} />
        </div>

        <div className="min-w-0 flex-1">
          <div className="flex items-center gap-2">
            <span className="font-display font-semibold text-[15px] truncate">
              {drive.letter} <span className="font-normal text-muted">{drive.label}</span>
            </span>
          </div>
          <div className="text-[11.5px] text-faint mt-0.5">
            {drive.kind} · {drive.fs}
          </div>
        </div>

        <span
          className={cn(
            'w-[20px] h-[20px] rounded-full border-[1.5px] grid place-items-center shrink-0 transition-colors',
            selected ? 'bg-brand border-brand text-[var(--brand-fg)]' : 'border-[var(--border-strong)]'
          )}
          aria-hidden="true"
        >
          {selected ? <Check className="w-3 h-3" strokeWidth={3} /> : null}
        </span>
      </div>

      <div className="mt-4 h-1.5 rounded-full bg-surface-2 overflow-hidden">
        <div className="h-full rounded-full" style={{ width: `${usedPct}%`, backgroundColor: barColor }} />
      </div>

      <div className="mt-2 flex items-center justify-between gap-2 text-xs">
        <span className="text-muted">
          {t('dashboard.usedOf', { used: formatBytes(used), total: formatBytes(drive.total) })}
        </span>
        <span
          className={cn(
            'font-semibold tabular-nums',
            tone === 'notrec' ? 'text-notrec' : tone === 'review' ? 'text-review' : 'text-text'
          )}
        >
          {tone === 'brand'
            ? t('dashboard.freeSpace', { free: formatBytes(drive.free) })
            : t('dashboard.gettingFull', { free: formatBytes(drive.free) })}
        </span>
      </div>
    </button>
  );
}
