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

  return (
    <div className="fixed left-[256px] right-6 bottom-4 z-20 bg-[#141c2b] light:bg-surface border border-[#2f3b52] rounded-[14px] px-4 py-3 flex flex-wrap items-center gap-3 shadow-2xl">
      <span className="font-bold text-[15px] tabular-nums">
        {t('cart.selected', {
          count: stats.count,
          size: formatBytes(stats.totalBytes),
        })}
      </span>

      {stats.safeBytes > 0 ? (
        <span className="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-xs font-semibold bg-safe/15 text-safe">
          ● {t('safety.safe')} {formatBytes(stats.safeBytes)}
        </span>
      ) : null}

      {stats.rebuildableBytes > 0 ? (
        <span className="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-xs font-semibold bg-rebuildable/15 text-[#7FB0FF]">
          ● {t('safety.rebuildable')} {formatBytes(stats.rebuildableBytes)}
        </span>
      ) : null}

      {stats.reviewBytes > 0 ? (
        <span className="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-xs font-semibold bg-review/15 text-review">
          ● {t('safety.review')} {formatBytes(stats.reviewBytes)}
        </span>
      ) : null}

      {stats.overrideCount > 0 ? (
        <span className="inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-xs font-semibold bg-notrec/15 text-[#FF8A8A]">
          ● {t('cart.overrideCount', { count: stats.overrideCount })}
        </span>
      ) : null}

      <span className="text-xs text-muted ml-1">
        {permanentDeleteSafe ? t('cart.permanentSafeNote') : t('cart.recycleNote')}
      </span>

      <div className="ml-auto flex items-center gap-2.5">
        <Button variant="secondary" size="sm" onClick={clearSelection}>
          {t('cart.clear')}
        </Button>
        <Button variant="primary" size="sm" onClick={() => setReviewDialogOpen(true)}>
          {t('cart.reviewClean')}
        </Button>
      </div>
    </div>
  );
}
