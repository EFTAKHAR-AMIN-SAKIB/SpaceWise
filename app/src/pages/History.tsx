import { ChevronDown, ChevronRight, Clock, Trash2 } from 'lucide-react';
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
} from '@/lib/api';
import { formatBytes, formatCount, formatRelativeTime } from '@/lib/format';
import { useSettingsStore } from '@/stores/settingsStore';
import type { HistoryRunDto, RecycleBinInfo } from '@/types/generated';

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

  const handleEmptyBin = async () => {
    await emptyRecycleBin().catch(() => {});
    setConfirmEmpty(false);
    await loadData();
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

      {confirmEmpty ? (
        <Card className="border-notrec/40 bg-notrec/10 flex flex-wrap items-center gap-3 text-xs">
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
                className="flex items-center gap-3 px-4 py-3.5 cursor-pointer hover:bg-surface-2/40"
              >
                {isOpen ? (
                  <ChevronDown className="w-4 h-4 text-muted" />
                ) : (
                  <ChevronRight className="w-4 h-4 text-muted" />
                )}
                <div className="flex-1">
                  <div className="font-semibold text-sm">
                    {t('history.itemsCleaned', {
                      formattedCount: formatCount(run.item_count, lang),
                      size: formatBytes(run.total_bytes),
                    })}
                  </div>
                  <div className="text-xs text-muted">
                    {formatRelativeTime(run.ts, lang)} ·{' '}
                    {run.method === 'recycle'
                      ? t('history.recycleMethod')
                      : t('history.permanentMethod')}
                  </div>
                </div>
                <SizeText bytes={run.total_bytes} />
              </div>

              {isOpen ? (
                <div className="border-t border-border bg-black/15 divide-y divide-border/60">
                  {run.items.map((item, idx) => (
                    <div key={`${item.path}-${idx}`} className="flex items-center gap-3 px-4 py-2.5 pl-10 text-xs">
                      <span className="flex-1 text-muted truncate">{item.path}</span>
                      <span className="text-[11px] text-muted">{item.status}</span>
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
