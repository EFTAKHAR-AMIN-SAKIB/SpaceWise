import { AlertTriangle, CheckCircle2, Loader2, ShieldCheck, Trash2 } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useNavigate } from 'react-router-dom';
import { Button } from '@/components/ui/Button';
import {
  emptyRecycleBin,
  executeClean,
  isTauriRuntime,
  openRecycleBin,
  preflightClean,
} from '@/lib/api';
import { subscribeCleanProgress } from '@/lib/events';
import { formatBytes } from '@/lib/format';
import { useScanStore } from '@/stores/scanStore';
import { computeSelectionStats, useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';
import { useUiStore } from '@/stores/uiStore';
import type { CleanProgress, CleanResult, PreflightReport } from '@/types/generated';

type DialogStage = 'preflight' | 'cleaning' | 'result';

export function ReviewCleanPreviewModal() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const open = useUiStore((s) => s.reviewDialogOpen);
  const setOpen = useUiStore((s) => s.setReviewDialogOpen);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const confirmedOverrides = useSelectionStore((s) => s.confirmedOverrides);
  const clearSelection = useSelectionStore((s) => s.clearSelection);
  const permanentDeleteSafe = useSettingsStore((s) => s.permanentDeleteSafe);
  const summary = useScanStore((s) => s.summary);

  const [stage, setStage] = useState<DialogStage>('preflight');
  const [loadingPreflight, setLoadingPreflight] = useState(false);
  const [report, setReport] = useState<PreflightReport | null>(null);
  const [progress, setProgress] = useState<CleanProgress | null>(null);
  const [result, setResult] = useState<CleanResult | null>(null);
  const [errorMsg, setErrorMsg] = useState<string | null>(null);
  const [reviewedPersonal, setReviewedPersonal] = useState(false);
  const [confirmEmpty, setConfirmEmpty] = useState(false);
  const [emptied, setEmptied] = useState(false);

  const stats = computeSelectionStats(selectedItems, confirmedOverrides);

  useEffect(() => {
    if (!open) return;
    setStage('preflight');
    setReport(null);
    setProgress(null);
    setResult(null);
    setErrorMsg(null);
    setReviewedPersonal(false);
    setConfirmEmpty(false);
    setEmptied(false);

    if (!summary || !isTauriRuntime()) return;

    const itemIds = Object.keys(selectedItems).map(Number);
    const overrides = Object.keys(confirmedOverrides)
      .filter((k) => confirmedOverrides[Number(k)])
      .map(Number);

    setLoadingPreflight(true);
    void preflightClean(summary.scan_id, itemIds, overrides)
      .then((rep) => {
        setReport(rep);
        setLoadingPreflight(false);
      })
      .catch((err) => {
        setErrorMsg(err instanceof Error ? err.message : String(err));
        setLoadingPreflight(false);
      });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open]);

  if (!open) return null;

  const handleStartClean = async () => {
    if (!report) return;
    setStage('cleaning');
    setErrorMsg(null);
    const unlisten = await subscribeCleanProgress((p) => {
      if (p.plan_id === report.plan_id) setProgress(p);
    });
    try {
      const mode = permanentDeleteSafe ? 'permanent_safe_only' : 'recycle';
      const res = await executeClean(report.plan_id, mode);
      setResult(res);
      clearSelection();
      setStage('result');
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
      setStage('preflight');
    } finally {
      unlisten();
    }
  };

  const handleEmptyRecycle = async () => {
    try {
      await emptyRecycleBin();
      setEmptied(true);
      setConfirmEmpty(false);
    } catch (err) {
      setErrorMsg(err instanceof Error ? err.message : String(err));
    }
  };

  const canClean =
    Boolean(report) &&
    !loadingPreflight &&
    (report ? report.ok.length + report.overrides.length > 0 : false) &&
    (!stats.hasReview || reviewedPersonal);

  return (
    <div
      className="fixed inset-0 z-40 grid place-items-center bg-black/65 p-4"
      onClick={() => (stage !== 'cleaning' ? setOpen(false) : undefined)}
    >
      <div
        className="w-[540px] max-w-full max-h-[85vh] overflow-y-auto bg-surface border border-border rounded-[14px] p-6 shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        {stage === 'preflight' ? (
          <>
            <div className="flex items-center gap-2.5 mb-3">
              <ShieldCheck className="w-5 h-5 text-brand" />
              <h2 className="text-lg font-semibold">{t('reviewModal.title')}</h2>
            </div>

            {loadingPreflight ? (
              <div className="py-8 flex items-center justify-center gap-2 text-sm text-muted">
                <Loader2 className="w-4 h-4 animate-spin" />
                {t('reviewModal.checking')}
              </div>
            ) : (
              <>
                {report && report.overrides.length > 0 ? (
                  <div className="mb-3 p-3 rounded-[10px] bg-notrec/10 border border-notrec/35 text-xs space-y-1.5">
                    <div className="font-semibold text-[#FF8A8A]">
                      {t('reviewModal.overridesTitle')} ({report.overrides.length})
                    </div>
                    {report.overrides.slice(0, 5).map((item) => (
                      <div key={item.item_id} className="flex justify-between gap-2 text-muted">
                        <span className="truncate">{item.name}</span>
                        <span className="tabular-nums shrink-0">{formatBytes(item.size_on_disk)}</span>
                      </div>
                    ))}
                  </div>
                ) : null}

                <div className="p-3.5 rounded-[10px] bg-surface-2 space-y-2 text-sm">
                  <div className="flex justify-between">
                    <span className="text-muted">{t('reviewModal.summary')}</span>
                    <b>
                      {report
                        ? `${report.ok.length + report.overrides.length} · ${formatBytes(report.total_bytes)}`
                        : `${stats.count} · ${formatBytes(stats.totalBytes)}`}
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

                {report && report.warnings.length > 0 ? (
                  <div className="mt-3 space-y-1.5">
                    {report.warnings.map((w, idx) => (
                      <div
                        key={idx}
                        className="p-2.5 rounded-lg bg-review/10 border border-review/30 text-xs text-review flex items-start gap-2"
                      >
                        <AlertTriangle className="w-3.5 h-3.5 shrink-0 mt-0.5" />
                        <span>{w.message}</span>
                      </div>
                    ))}
                  </div>
                ) : null}

                {report && report.blocked.length > 0 ? (
                  <div className="mt-3 p-3 rounded-[10px] bg-surface-2 border border-border text-xs space-y-1.5">
                    <div className="font-semibold text-muted">
                      {t('reviewModal.blockedTitle')} ({report.blocked.length})
                    </div>
                    {report.blocked.slice(0, 6).map((b) => (
                      <div key={b.item_id} className="text-muted">
                        <b className="text-text">{b.name}:</b> {b.reason}
                      </div>
                    ))}
                  </div>
                ) : null}

                <p className="text-xs text-muted mt-3">
                  {permanentDeleteSafe
                    ? t('reviewModal.permanentMethod')
                    : t('reviewModal.recycleMethod')}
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

                {errorMsg ? (
                  <div className="mt-3 text-xs text-notrec">{errorMsg}</div>
                ) : null}
              </>
            )}

            <div className="flex justify-end gap-2 mt-5">
              <Button variant="secondary" onClick={() => setOpen(false)}>
                {t('reviewModal.close')}
              </Button>
              <Button
                variant="primary"
                disabled={!canClean}
                onClick={() => void handleStartClean()}
              >
                {t('reviewModal.cleanNow')}
              </Button>
            </div>
          </>
        ) : stage === 'cleaning' ? (
          <div className="py-6 text-center space-y-3">
            <Loader2 className="w-8 h-8 text-brand animate-spin mx-auto" />
            <h2 className="text-lg font-semibold">{t('reviewModal.cleaningTitle')}</h2>
            <div className="text-xs text-muted truncate">
              {progress?.current_path ?? '…'}
            </div>
            <div className="text-sm font-semibold tabular-nums">
              {progress ? `${progress.done} / ${progress.total} · ${formatBytes(progress.freed_bytes)}` : '…'}
            </div>
          </div>
        ) : (
          <div className="space-y-4">
            <div className="flex items-center gap-3">
              <CheckCircle2 className="w-7 h-7 text-safe shrink-0" />
              <div>
                <h2 className="text-xl font-bold">
                  {result && result.permanent_bytes > 0 && result.recycled_bytes === 0
                    ? t('reviewModal.resultFreed', { size: formatBytes(result.freed_bytes) })
                    : t('reviewModal.resultMoved', {
                        size: formatBytes(result?.freed_bytes ?? 0),
                      })}
                </h2>
                <div className="text-xs text-muted">
                  {t('reviewModal.resultSubtitle', {
                    cleaned: result?.cleaned_count ?? 0,
                    skipped: result?.skipped_count ?? 0,
                  })}
                </div>
              </div>
            </div>

            {result && result.outcomes.some((o) => o.status === 'skipped') ? (
              <div className="p-3 rounded-[10px] bg-review/10 border border-review/30 text-xs space-y-1 max-h-40 overflow-y-auto">
                {result.outcomes
                  .filter((o) => o.status === 'skipped')
                  .map((o) => (
                    <div key={o.item_id} className="text-muted">
                      <b className="text-text">{o.path}:</b> {o.reason}
                    </div>
                  ))}
              </div>
            ) : null}

            {result && result.recycled_bytes > 0 && !emptied ? (
              <div className="p-3 rounded-[10px] bg-surface-2 text-xs space-y-2">
                <p className="text-muted">{t('reviewModal.emptyRecycleNote')}</p>
                {confirmEmpty ? (
                  <div className="flex items-center gap-2">
                    <span className="text-notrec font-medium flex-1">
                      {t('reviewModal.emptyConfirm')}
                    </span>
                    <Button size="sm" variant="secondary" onClick={() => setConfirmEmpty(false)}>
                      {t('app.cancel')}
                    </Button>
                    <Button size="sm" variant="danger" onClick={() => void handleEmptyRecycle()}>
                      {t('reviewModal.confirmEmpty')}
                    </Button>
                  </div>
                ) : null}
              </div>
            ) : null}

            <div className="flex flex-wrap justify-end gap-2">
              <Button variant="secondary" onClick={() => void openRecycleBin()}>
                <Trash2 className="w-3.5 h-3.5" />
                {t('history.openRecycleBin')}
              </Button>
              {result && result.recycled_bytes > 0 && !emptied && !confirmEmpty ? (
                <Button variant="secondary" onClick={() => setConfirmEmpty(true)}>
                  {t('reviewModal.emptyRecycleBtn')}
                </Button>
              ) : null}
              <Button
                variant="primary"
                onClick={() => {
                  setOpen(false);
                  navigate('/');
                }}
              >
                {t('reviewModal.backToDashboard')}
              </Button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
