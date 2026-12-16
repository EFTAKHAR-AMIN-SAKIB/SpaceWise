import { ChevronDown, ChevronRight, Trash2 } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { MOCK_HISTORY_RUNS } from '@/data/mockData';
import { formatBytes, formatRelativeTime } from '@/lib/format';
import { useSettingsStore } from '@/stores/settingsStore';

export function History() {
  const { t } = useTranslation();
  const lang = useSettingsStore((s) => s.language);
  const [expanded, setExpanded] = useState<Record<string, boolean>>({ 'run-1': true });
  const [recycleNote, setRecycleNote] = useState(false);

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="text-sm text-muted">{t('history.subtitle')}</p>
        <Button
          size="sm"
          onClick={() => {
            setRecycleNote(true);
            setTimeout(() => setRecycleNote(false), 2500);
          }}
        >
          <Trash2 className="w-3.5 h-3.5" />
          {t('history.openRecycleBin')}
        </Button>
      </div>

      {recycleNote ? (
        <div className="text-xs text-brand">{t('drawer.explorerPreviewToast')}</div>
      ) : null}

      {MOCK_HISTORY_RUNS.map((run) => {
        const isOpen = Boolean(expanded[run.id]);
        return (
          <Card key={run.id} className="p-0 overflow-hidden">
            <div
              onClick={() => setExpanded((prev) => ({ ...prev, [run.id]: !prev[run.id] }))}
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
                    count: run.itemCount,
                    size: formatBytes(run.totalBytes),
                  })}
                </div>
                <div className="text-xs text-muted">
                  {formatRelativeTime(run.timestamp, lang)} ·{' '}
                  {run.method === 'recycle'
                    ? t('history.recycleMethod')
                    : t('history.permanentMethod')}
                </div>
              </div>
              <SizeText bytes={run.totalBytes} />
            </div>

            {isOpen ? (
              <div className="border-t border-border bg-black/15 divide-y divide-border/60">
                {run.items.map((item) => (
                  <div key={item.path} className="flex items-center gap-3 px-4 py-2.5 pl-10 text-xs">
                    <span className="flex-1 text-muted truncate">{item.path}</span>
                    <SafetyBadge safety={item.safety} />
                    <SizeText bytes={item.sizeOnDisk} className="min-w-[68px] text-right" />
                  </div>
                ))}
              </div>
            ) : null}
          </Card>
        );
      })}
    </div>
  );
}
