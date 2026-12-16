import { ShieldCheck } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '@/components/ui/Button';
import { formatBytes } from '@/lib/format';
import { computeSelectionStats, useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';
import { useUiStore } from '@/stores/uiStore';

export function ReviewCleanPreviewModal() {
  const { t } = useTranslation();
  const open = useUiStore((s) => s.reviewDialogOpen);
  const setOpen = useUiStore((s) => s.setReviewDialogOpen);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const confirmedOverrides = useSelectionStore((s) => s.confirmedOverrides);
  const permanentDeleteSafe = useSettingsStore((s) => s.permanentDeleteSafe);
  const [reviewedPersonal, setReviewedPersonal] = useState(false);

  if (!open) return null;

  const stats = computeSelectionStats(selectedItems, confirmedOverrides);

  return (
    <div
      className="fixed inset-0 z-40 grid place-items-center bg-black/65 p-4"
      onClick={() => setOpen(false)}
    >
      <div
        className="w-[500px] max-w-full bg-surface border border-border rounded-[14px] p-6 shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-center gap-2.5 mb-3">
          <ShieldCheck className="w-5 h-5 text-brand" />
          <h2 className="text-lg font-semibold">{t('reviewModal.title')}</h2>
        </div>

        <div className="p-3.5 rounded-[10px] bg-surface-2 space-y-2 text-sm">
          <div className="flex justify-between">
            <span className="text-muted">{t('reviewModal.summary')}</span>
            <b>
              {stats.count} · {formatBytes(stats.totalBytes)}
            </b>
          </div>
          {stats.safeBytes > 0 ? (
            <div className="flex justify-between text-xs text-safe">
              <span>{t('safety.safe')}</span>
              <span>{formatBytes(stats.safeBytes)}</span>
            </div>
          ) : null}
          {stats.rebuildableBytes > 0 ? (
            <div className="flex justify-between text-xs text-[#7FB0FF]">
              <span>{t('safety.rebuildable')}</span>
              <span>{formatBytes(stats.rebuildableBytes)}</span>
            </div>
          ) : null}
          {stats.reviewBytes > 0 ? (
            <div className="flex justify-between text-xs text-review">
              <span>{t('safety.review')}</span>
              <span>{formatBytes(stats.reviewBytes)}</span>
            </div>
          ) : null}
          {stats.notRecBytes > 0 ? (
            <div className="flex justify-between text-xs text-notrec">
              <span>{t('safety.not_recommended')}</span>
              <span>{formatBytes(stats.notRecBytes)}</span>
            </div>
          ) : null}
        </div>

        <p className="text-xs text-muted mt-3">
          {permanentDeleteSafe ? t('reviewModal.permanentMethod') : t('reviewModal.recycleMethod')}
        </p>

        {stats.hasReview ? (
          <label className="flex items-center gap-2 text-xs mt-3 cursor-pointer">
            <input
              type="checkbox"
              checked={reviewedPersonal}
              onChange={(e) => setReviewedPersonal(e.target.checked)}
              className="accent-brand"
            />
            <span>{t('reviewModal.reviewCheckbox')}</span>
          </label>
        ) : null}

        <div className="mt-4 p-3 rounded-lg bg-brand/10 border border-brand/25 text-xs text-brand">
          {t('reviewModal.phaseNotice')}
        </div>

        <div className="flex justify-end gap-2 mt-5">
          <Button variant="secondary" onClick={() => setOpen(false)}>
            {t('reviewModal.close')}
          </Button>
          <Button
            variant="primary"
            disabled={stats.hasReview && !reviewedPersonal}
            onClick={() => setOpen(false)}
          >
            {t('reviewModal.confirmMock')}
          </Button>
        </div>
      </div>
    </div>
  );
}
