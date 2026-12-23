import { ChevronRight, Clock, Loader2, Trash2, Undo2 } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { EmptyState } from '@/components/EmptyState';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import {
  emptyRecycleBin,
  getHistory,
  getRecycleBinInfo,
  openRecycleBin,
  restoreHistoryItem,
} from '@/lib/api';
import { formatBytes, formatCount, formatDateTime, formatRelativeTime } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useSettingsStore } from '@/stores/settingsStore';
import type { HistoryRunDto, RecycleBinInfo } from '@/types/generated';

/** Backend messages that have a translated version. */
const RESTORE_ERRORS: [string, string][] = [
  ['no longer in the Recycle Bin', 'notInBin'],
  ['already exists', 'exists'],
];

export function History() {
  const { t } = useTranslation();
  const lang = useSettingsStore((s) => s.language);
  const [runs, setRuns] = useState<HistoryRunDto[]>([]);
  const [binInfo, setBinInfo] = useState<RecycleBinInfo | null>(null);
  const [expanded, setExpanded] = useState<Record<string, boolean>>({});
  const [confirmEmpty, setConfirmEmpty] = useState(false);

  const loadData = async () => {
    const [h, rb] = await Promise.all([
      getHistory().catch(() => []),
      getRecycleBinInfo().catch(() => null),
    ]);
    setRuns(h);
    setBinInfo(rb);
    if (h[0]) {
      setExpanded((prev) => ({ ...prev, [h[0].run_id]: true }));
    }
  };

  useEffect(() => {
    void loadData();
  }, []);

  const [restoring, setRestoring] = useState<number | null>(null);
  const [restoreErrors, setRestoreErrors] = useState<Record<number, string>>({});
  const [binError, setBinError] = useState<string | null>(null);

  const handleEmptyBin = async () => {
    setBinError(null);
    await emptyRecycleBin().catch((err: unknown) =>
      setBinError(err instanceof Error ? err.message : String(err))
    );
    setConfirmEmpty(false);
    await loadData();
  };

  const handleRestore = async (id: number) => {
    setRestoring(id);
    setRestoreErrors((prev) => ({ ...prev, [id]: '' }));
    try {
      await restoreHistoryItem(id);
      const [h, rb] = await Promise.all([getHistory(), getRecycleBinInfo().catch(() => null)]);
      setRuns(h);
      setBinInfo(rb);
    } catch (err) {
      const raw = err instanceof Error ? err.message : String(err);
      const known = RESTORE_ERRORS.find(([text]) => raw.includes(text));
      setRestoreErrors((prev) => ({ ...prev, [id]: known ? t(`history.restoreError.${known[1]}`) : raw }));
    } finally {
      setRestoring(null);
    }
  };

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <p className="text-sm text-muted">{t('history.subtitle')}</p>
          {binInfo ? (
            <div className="text-xs text-muted mt-1">
              {t('history.recycleBinStatus', {
                size: formatBytes(binInfo.size_bytes),
                formattedCount: formatCount(binInfo.item_count, lang),
              })}
            </div>
          ) : null}
        </div>
        <div className="flex items-center gap-2">
          <Button size="sm" onClick={() => void openRecycleBin()}>
            <Trash2 className="w-3.5 h-3.5" />
            {t('history.openRecycleBin')}
          </Button>
          {binInfo && binInfo.item_count > 0 ? (
            <Button size="sm" variant="secondary" onClick={() => setConfirmEmpty(true)}>
              {t('history.emptyRecycleBin')}
            </Button>
          ) : null}
        </div>
      </div>

      {binError ? <div className="text-xs text-notrec">{binError}</div> : null}

      {confirmEmpty ? (
        <Card className="border-notrec/35 bg-notrec/[0.07] flex flex-wrap items-center gap-3 text-xs">
          <span className="text-notrec font-medium flex-1">{t('reviewModal.emptyConfirm')}</span>
          <Button size="sm" variant="secondary" onClick={() => setConfirmEmpty(false)}>
            {t('app.cancel')}
          </Button>
          <Button size="sm" variant="danger" onClick={() => void handleEmptyBin()}>
            {t('reviewModal.confirmEmpty')}
          </Button>
        </Card>
      ) : null}

      {runs.length === 0 ? (
        <EmptyState
          icon={<Clock className="w-6 h-6" />}
          title={t('history.emptyTitle')}
          description={t('history.emptyDesc')}
        />
      ) : (
        runs.map((run) => {
          const isOpen = Boolean(expanded[run.run_id]);
          return (
            <Card key={run.run_id} className="p-0 overflow-hidden">
              <div
                onClick={() => setExpanded((prev) => ({ ...prev, [run.run_id]: !prev[run.run_id] }))}
                className="flex items-center gap-3 px-4 py-3.5 cursor-pointer hover:bg-surface-2/50"
              >
                <ChevronRight
                  className={cn('w-4 h-4 text-muted transition-transform duration-200', isOpen && 'rotate-90')}
                />
                <div className="flex-1">
                  <div className="font-semibold text-sm">
                    {t('history.itemsCleaned', {
                      formattedCount: formatCount(run.item_count, lang),
                      size: formatBytes(run.total_bytes),
                    })}
                  </div>
                  <div className="text-xs text-muted">
                    <span title={formatDateTime(run.ts, lang)}>{formatRelativeTime(run.ts, lang)}</span> ·{' '}
                    {run.method === 'recycle'
                      ? t('history.recycleMethod')
                      : t('history.permanentMethod')}
                  </div>
                </div>
                <SizeText bytes={run.total_bytes} />
              </div>

              {isOpen ? (
                <div className="border-t border-border bg-bg/50 divide-y divide-border/60 max-h-[420px] overflow-y-auto">
                  {run.items.map((item) => (
                    <div key={item.id} className="flex items-center gap-3 px-4 py-2.5 pl-10 text-xs">
                      <span className="flex-1 min-w-0">
                        <span className="block text-muted truncate" title={item.path}>{item.path}</span>
                        {restoreErrors[item.id] ? (
                          <span className="block text-notrec mt-0.5">{restoreErrors[item.id]}</span>
                        ) : null}
                      </span>
                      {item.status === 'cleaned' && item.method === 'recycle' ? (
                        <Button
                          size="sm"
                          variant="quiet"
                          disabled={restoring !== null}
                          onClick={() => void handleRestore(item.id)}
                        >
                          {restoring === item.id ? (
                            <Loader2 className="w-3.5 h-3.5 animate-spin" />
                          ) : (
                            <Undo2 className="w-3.5 h-3.5" />
                          )}
                          {t('history.restore')}
                        </Button>
                      ) : null}
                      <span
                        className={cn(
                          'text-[11px] font-medium',
                          item.status === 'cleaned'
                            ? 'text-safe'
                            : item.status === 'restored'
                              ? 'text-brand'
                              : 'text-review'
                        )}
                      >
                        {t(`history.status.${item.status}`, { defaultValue: item.status })}
                      </span>
                      <SafetyBadge safety={item.safety} />
                      <SizeText bytes={item.size_on_disk} className="min-w-[68px] text-right" />
                    </div>
                  ))}
                </div>
              ) : null}
            </Card>
          );
        })
      )}
    </div>
  );
}
