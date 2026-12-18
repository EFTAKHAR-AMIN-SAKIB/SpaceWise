import { ArrowRight, Trash2, X } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { Button } from '@/components/ui/Button';
import { formatBytes } from '@/lib/format';
import { computeSelectionStats, useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';
import { useUiStore } from '@/stores/uiStore';

export function SelectionCart() {
  const { t } = useTranslation();
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const confirmedOverrides = useSelectionStore((s) => s.confirmedOverrides);
  const clearSelection = useSelectionStore((s) => s.clearSelection);
  const permanentDeleteSafe = useSettingsStore((s) => s.permanentDeleteSafe);
  const setReviewDialogOpen = useUiStore((s) => s.setReviewDialogOpen);

  const stats = computeSelectionStats(selectedItems, confirmedOverrides);
  if (stats.count === 0) return null;

  const parts = [
    { bytes: stats.safeBytes, color: 'var(--safe)', label: t('safety.safe') },
    { bytes: stats.rebuildableBytes, color: 'var(--rebuildable)', label: t('safety.rebuildable') },
    { bytes: stats.reviewBytes, color: 'var(--review)', label: t('safety.review') },
    { bytes: stats.notRecBytes, color: 'var(--notrec)', label: t('safety.not_recommended') },
  ].filter((p) => p.bytes > 0);

  return (
    <div className="fixed left-[260px] right-6 bottom-5 z-20 flex justify-center pointer-events-none">
      <div
        role="region"
        aria-label={t('cart.regionLabel')}
        className="pointer-events-auto w-full max-w-[920px] bg-raised border border-[var(--border-strong)] rounded-[16px] pl-4 pr-3 py-3 flex flex-wrap items-center gap-x-4 gap-y-2 shadow-float animate-rise"
      >
        <div className="flex items-center gap-3 min-w-0">
          <div className="w-9 h-9 rounded-[10px] bg-brand/12 text-brand grid place-items-center shrink-0">
            <Trash2 className="w-[17px] h-[17px]" strokeWidth={1.9} />
          </div>
          <div className="min-w-0">
            <div className="font-display font-semibold text-[15px] tabular-nums leading-tight">
              {t('cart.selected', { count: stats.count, size: formatBytes(stats.totalBytes) })}
            </div>
            <div className="text-[11.5px] text-muted truncate">
              {permanentDeleteSafe ? t('cart.permanentSafeNote') : t('cart.recycleNote')}
            </div>
          </div>
        </div>

        <div className="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-muted">
          {parts.map((p) => (
            <span key={p.label} className="inline-flex items-center gap-1.5">
              <span className="w-2 h-2 rounded-[3px]" style={{ backgroundColor: p.color }} />
              {p.label}
              <b className="text-text font-semibold tabular-nums">{formatBytes(p.bytes)}</b>
            </span>
          ))}
          {stats.overrideCount > 0 ? (
            <span className="text-notrec font-semibold">
              {t('cart.overrideCount', { count: stats.overrideCount })}
            </span>
          ) : null}
        </div>

        <div className="ml-auto flex items-center gap-1.5">
          <Button variant="ghost" size="sm" onClick={clearSelection}>
            <X className="w-3.5 h-3.5" />
            {t('cart.clear')}
          </Button>
          <Button variant="primary" onClick={() => setReviewDialogOpen(true)}>
            {t('cart.reviewClean')}
            <ArrowRight className="w-4 h-4" />
          </Button>
        </div>
      </div>
    </div>
  );
}
