import { BarChart3, ExternalLink, Play } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { EmptyState } from '@/components/EmptyState';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Checkbox } from '@/components/ui/Checkbox';
import { getItems, openInExplorer } from '@/lib/api';
import { formatRelativeTime, truncateMiddle } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useScanStore } from '@/stores/scanStore';
import { useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';
import type { Item } from '@/types/generated';

export function LargeOld() {
  const { t } = useTranslation();
  const lang = useSettingsStore((s) => s.language);
  const largeFileMinMb = useSettingsStore((s) => s.largeFileMinMb);
  const oldFileDays = useSettingsStore((s) => s.oldFileDays);
  const setLargeFileMinMb = useSettingsStore((s) => s.setLargeFileMinMb);
  const setOldFileDays = useSettingsStore((s) => s.setOldFileDays);
  const summary = useScanStore((s) => s.summary);
  const startScan = useScanStore((s) => s.startScan);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const toggleItem = useSelectionStore((s) => s.toggleItem);

  const [tab, setTab] = useState<'large' | 'old'>('large');
  const [items, setItems] = useState<Item[]>([]);

  useEffect(() => {
    if (!summary) return;
    let cancelled = false;
    void getItems(
      summary.scan_id,
      {
        rule_id: null,
        category: null,
        safety: null,
        min_size: tab === 'large' ? largeFileMinMb * 1024 * 1024 : null,
        older_than_days: tab === 'old' ? oldFileDays : null,
        path_prefix: null,
        search: null,
      },
      'size_desc',
      0,
      100
    )
      .then((res) => {
        if (!cancelled) setItems(res.items);
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [summary, tab, largeFileMinMb, oldFileDays]);

  if (!summary) {
    return (
      <EmptyState
        icon={<BarChart3 className="w-6 h-6" />}
        title={t('app.noScanTitle')}
        description={t('app.noScanDesc')}
        action={
          <Button variant="primary" onClick={() => void startScan('full')}>
            <Play className="w-4 h-4" />
            {t('app.runFullScan')}
          </Button>
        }
      />
    );
  }

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center gap-3">
        <div className="flex gap-2">
          <button
            type="button"
            onClick={() => setTab('large')}
            className={cn(
              'px-4 py-2 rounded-btn border text-sm font-medium',
              tab === 'large'
                ? 'border-brand text-brand bg-brand/10'
                : 'border-border text-muted hover:text-text'
            )}
          >
            {t('largeOld.tabLarge')}
          </button>
          <button
            type="button"
            onClick={() => setTab('old')}
            className={cn(
              'px-4 py-2 rounded-btn border text-sm font-medium',
              tab === 'old'
                ? 'border-brand text-brand bg-brand/10'
                : 'border-border text-muted hover:text-text'
            )}
          >
            {t('largeOld.tabOld')}
          </button>
        </div>

        <div className="ml-auto flex items-center gap-2 text-xs text-muted">
          {tab === 'large' ? (
            <>
              <span>{t('largeOld.minSizeLabel')}</span>
              <input
                type="number"
                min={10}
                value={largeFileMinMb}
                onChange={(e) => setLargeFileMinMb(Number(e.target.value) || 100)}
                className="w-24 px-2.5 py-1.5 rounded-btn bg-surface border border-border text-text text-xs"
              />
            </>
          ) : (
            <>
              <span>{t('largeOld.olderThanLabel')}</span>
              <input
                type="number"
                min={30}
                value={oldFileDays}
                onChange={(e) => setOldFileDays(Number(e.target.value) || 30)}
                className="w-24 px-2.5 py-1.5 rounded-btn bg-surface border border-border text-text text-xs"
              />
            </>
          )}
        </div>
      </div>

      <Card className="p-0 overflow-hidden divide-y divide-border">
        {items.map((item) => (
          <div key={item.id} className="flex items-center gap-3 px-4 py-3 hover:bg-surface-2/40">
            <Checkbox
              checked={Boolean(selectedItems[item.id])}
              ariaLabel={item.name}
              onToggle={() =>
                toggleItem({
                  id: item.id,
                  name: item.name,
                  path: item.path,
                  sizeOnDisk: item.size_on_disk,
                  safety: item.safety,
                })
              }
            />
            <div className="flex-1 min-w-0">
              <div className="font-semibold text-sm truncate">{item.name}</div>
              <div className="text-xs text-muted truncate">{truncateMiddle(item.path, 66)}</div>
            </div>
            <span className="text-xs text-muted whitespace-nowrap">
              {formatRelativeTime(item.modified, lang)}
            </span>
            <SafetyBadge safety={item.safety} />
            <SizeText bytes={item.size_on_disk} className="min-w-[78px] text-right text-sm" />
            <Button
              size="sm"
              variant="ghost"
              onClick={() => void openInExplorer(summary.scan_id, item.id)}
            >
              <ExternalLink className="w-3.5 h-3.5" />
            </Button>
          </div>
        ))}
      </Card>
    </div>
  );
}
