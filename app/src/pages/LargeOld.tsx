import { useVirtualizer } from '@tanstack/react-virtual';
import { BarChart3, ExternalLink, Info, Play } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useSearchParams } from 'react-router-dom';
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
import { useUiStore } from '@/stores/uiStore';
import type { Item } from '@/types/generated';

const PAGE_SIZE = 150;

export function LargeOld() {
  const { t } = useTranslation();
  const [searchParams, setSearchParams] = useSearchParams();
  const lang = useSettingsStore((s) => s.language);
  const largeFileMinMb = useSettingsStore((s) => s.largeFileMinMb);
  const oldFileDays = useSettingsStore((s) => s.oldFileDays);
  const setLargeFileMinMb = useSettingsStore((s) => s.setLargeFileMinMb);
  const setOldFileDays = useSettingsStore((s) => s.setOldFileDays);
  const summary = useScanStore((s) => s.summary);
  const scanRevision = useScanStore((s) => s.scanRevision);
  const startScan = useScanStore((s) => s.startScan);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const toggleItem = useSelectionStore((s) => s.toggleItem);
  const openDrawer = useUiStore((s) => s.openDrawer);

  const tabParam = searchParams.get('tab');
  const [tab, setTab] = useState<'large' | 'old'>(tabParam === 'old' ? 'old' : 'large');
  const [sort, setSort] = useState('size_desc');
  const [items, setItems] = useState<Item[]>([]);
  const [total, setTotal] = useState(0);
  const [page, setPage] = useState(0);
  const scrollRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (tabParam === 'large' || tabParam === 'old') setTab(tabParam);
  }, [tabParam]);

  const loadPage = async (targetPage: number, append: boolean) => {
    if (!summary) return;
    const res = await getItems(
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
      sort,
      targetPage,
      PAGE_SIZE
    );
    setTotal(res.total);
    setPage(targetPage);
    setItems((prev) => (append ? [...prev, ...res.items] : res.items));
  };

  useEffect(() => {
    if (!summary) return;
    void loadPage(0, false);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [summary, scanRevision, tab, largeFileMinMb, oldFileDays, sort]);

  const rowVirtualizer = useVirtualizer({
    count: items.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => 58,
    overscan: 8,
  });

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
            onClick={() => {
              setTab('large');
              setSearchParams({ tab: 'large' });
            }}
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
            onClick={() => {
              setTab('old');
              setSearchParams({ tab: 'old' });
            }}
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

          <select
            value={sort}
            onChange={(e) => setSort(e.target.value)}
            className="px-2.5 py-1.5 rounded-btn bg-surface border border-border text-xs text-text"
          >
            <option value="size_desc">{t('categoriesPage.sortSizeDesc')}</option>
            <option value="modified_desc">{t('categoriesPage.sortDateDesc')}</option>
            <option value="name_asc">{t('categoriesPage.sortNameAsc')}</option>
          </select>
        </div>
      </div>

      <Card className="p-0 overflow-hidden">
        <div ref={scrollRef} className="max-h-[520px] overflow-y-auto">
          <div
            style={{
              height: `${rowVirtualizer.getTotalSize()}px`,
              position: 'relative',
            }}
          >
            {rowVirtualizer.getVirtualItems().map((vRow) => {
              const item = items[vRow.index];
              if (!item) return null;
              const isLocked = item.flags.locked || item.safety === 'locked';
              return (
                <div
                  key={item.id}
                  style={{
                    position: 'absolute',
                    top: 0,
                    left: 0,
                    width: '100%',
                    height: `${vRow.size}px`,
                    transform: `translateY(${vRow.start}px)`,
                  }}
                  className="flex items-center gap-3 px-4 border-b border-border hover:bg-surface-2/40"
                >
                  <Checkbox
                    checked={Boolean(selectedItems[item.id])}
                    locked={isLocked}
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
                    <div className="text-xs text-muted truncate">
                      {truncateMiddle(item.path, 66)}
                    </div>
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
                  <Button
                    size="sm"
                    variant="ghost"
                    onClick={() =>
                      openDrawer({
                        title: item.name,
                        safety: item.safety,
                        why: 'Large or old file found during scan.',
                        impact: 'Deleting moves this file to the Recycle Bin.',
                        undo: 'Restore from the Windows Recycle Bin.',
                        path: item.path,
                        sizeOnDisk: item.size_on_disk,
                        scanId: summary.scan_id,
                        itemId: item.id,
                      })
                    }
                  >
                    <Info className="w-3.5 h-3.5" />
                  </Button>
                </div>
              );
            })}
          </div>
        </div>

        {items.length < total ? (
          <div className="px-4 py-2 border-t border-border flex justify-center">
            <Button size="sm" variant="ghost" onClick={() => void loadPage(page + 1, true)}>
              {t('app.loadMore')} ({items.length} / {total})
            </Button>
          </div>
        ) : null}
      </Card>
    </div>
  );
}
