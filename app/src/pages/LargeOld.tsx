import { useVirtualizer } from '@tanstack/react-virtual';
import { BarChart3, Loader2, SearchX } from 'lucide-react';
import { useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useSearchParams } from 'react-router-dom';
import { EmptyState } from '@/components/EmptyState';
import { ErrorState } from '@/components/ErrorState';
import { ItemRow } from '@/components/ItemRow';
import { NoScanState } from '@/components/NoScanState';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { NumberField } from '@/components/ui/NumberField';
import { useItemSelect } from '@/hooks/useItemSelect';
import { usePagedItems } from '@/hooks/usePagedItems';
import { openInExplorer } from '@/lib/api';
import { cn } from '@/lib/utils';
import { useScanStore } from '@/stores/scanStore';
import { useSettingsStore } from '@/stores/settingsStore';
import { useUiStore } from '@/stores/uiStore';
import type { Item } from '@/types/generated';

export function LargeOld() {
  const { t } = useTranslation();
  const [searchParams, setSearchParams] = useSearchParams();
  const largeFileMinMb = useSettingsStore((s) => s.largeFileMinMb);
  const oldFileDays = useSettingsStore((s) => s.oldFileDays);
  const setLargeFileMinMb = useSettingsStore((s) => s.setLargeFileMinMb);
  const setOldFileDays = useSettingsStore((s) => s.setOldFileDays);
  const summary = useScanStore((s) => s.summary);
  const scanRevision = useScanStore((s) => s.scanRevision);
  const openDrawer = useUiStore((s) => s.openDrawer);
  const { toggle, selectedItems } = useItemSelect();

  const tab: 'large' | 'old' = searchParams.get('tab') === 'old' ? 'old' : 'large';
  const [sort, setSort] = useState('size_desc');
  const scrollRef = useRef<HTMLDivElement>(null);

  const { items, total, loading, error, loadMore, hasMore } = usePagedItems({
    scanId: summary?.scan_id ?? null,
    revision: scanRevision,
    sort,
    filter: {
      min_size: tab === 'large' ? largeFileMinMb * 1024 * 1024 : null,
      older_than_days: tab === 'old' ? oldFileDays : null,
    },
  });

  const rowVirtualizer = useVirtualizer({
    count: items.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => 56,
    overscan: 8,
  });

  if (!summary) return <NoScanState icon={<BarChart3 className="w-6 h-6" />} />;

  const showInfo = (item: Item) =>
    openDrawer({
      title: item.name,
      safety: item.safety,
      why: tab === 'large' ? t('largeOld.drawerWhyLarge') : t('largeOld.drawerWhyOld'),
      impact: t('categoriesPage.drawerImpact'),
      undo: t('categoriesPage.drawerUndo'),
      path: item.path,
      sizeOnDisk: item.size_on_disk,
      scanId: summary.scan_id,
      itemId: item.id,
    });

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center gap-3">
        <div role="tablist" className="inline-flex rounded-[11px] border border-border bg-surface p-1">
          {(['large', 'old'] as const).map((id) => (
            <button
              key={id}
              type="button"
              role="tab"
              aria-selected={tab === id}
              onClick={() => setSearchParams({ tab: id })}
              className={cn(
                'px-4 h-8 rounded-[8px] text-sm transition-colors',
                tab === id ? 'bg-surface-2 text-text font-semibold' : 'text-muted hover:text-text'
              )}
            >
              {id === 'large' ? t('largeOld.tabLarge') : t('largeOld.tabOld')}
            </button>
          ))}
        </div>

        <div className="ml-auto flex flex-wrap items-center gap-2 text-xs text-muted">
          {tab === 'large' ? (
            <>
              <span>{t('largeOld.minSizeLabel')}</span>
              <NumberField
                value={largeFileMinMb}
                min={10}
                suffix="MB"
                onCommit={setLargeFileMinMb}
                className="w-28"
                ariaLabel={t('largeOld.minSizeLabel')}
              />
            </>
          ) : (
            <>
              <span>{t('largeOld.olderThanLabel')}</span>
              <NumberField
                value={oldFileDays}
                min={30}
                suffix={t('largeOld.daysUnit')}
                onCommit={setOldFileDays}
                className="w-28"
                ariaLabel={t('largeOld.olderThanLabel')}
              />
            </>
          )}

          <select
            value={sort}
            onChange={(e) => setSort(e.target.value)}
            className="field text-xs h-[34px]"
            aria-label={t('categoriesPage.sortLabel')}
          >
            <option value="size_desc">{t('categoriesPage.sortSizeDesc')}</option>
            <option value="modified_asc">{t('categoriesPage.sortDateAsc')}</option>
            <option value="modified_desc">{t('categoriesPage.sortDateDesc')}</option>
            <option value="name_asc">{t('categoriesPage.sortNameAsc')}</option>
          </select>
        </div>
      </div>

      <p className="text-[13px] text-muted">
        {tab === 'large' ? t('largeOld.introLarge') : t('largeOld.introOld')}
      </p>

      {error ? <ErrorState title={t('errors.load')} message={error} /> : null}

      {!loading && items.length === 0 ? (
        <EmptyState
          icon={<SearchX className="w-6 h-6" />}
          title={t('largeOld.emptyTitle')}
          description={tab === 'large' ? t('largeOld.emptyLarge') : t('largeOld.emptyOld')}
        />
      ) : (
        <Card className="p-0 overflow-hidden">
          <div className="flex items-center justify-between px-4 py-2 border-b border-border text-xs text-muted">
            <span>{t('categoriesPage.showing', { shown: items.length, total })}</span>
            {loading ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : null}
          </div>
          <div ref={scrollRef} className="max-h-[580px] overflow-y-auto">
            <div style={{ height: `${rowVirtualizer.getTotalSize()}px`, position: 'relative' }}>
              {rowVirtualizer.getVirtualItems().map((vRow) => {
                const item = items[vRow.index];
                if (!item) return null;
                return (
                  <ItemRow
                    key={item.id}
                    item={item}
                    checked={Boolean(selectedItems[item.id])}
                    onToggle={() => toggle(item)}
                    onOpen={() => void openInExplorer(summary.scan_id, item.id)}
                    onInfo={() => showInfo(item)}
                    style={{
                      position: 'absolute',
                      top: 0,
                      left: 0,
                      width: '100%',
                      height: `${vRow.size}px`,
                      transform: `translateY(${vRow.start}px)`,
                    }}
                  />
                );
              })}
            </div>
          </div>

          {hasMore ? (
            <div className="px-4 py-2 border-t border-border flex justify-center">
              <Button size="sm" variant="ghost" disabled={loading} onClick={loadMore}>
                {t('app.loadMore')} ({items.length} / {total})
              </Button>
            </div>
          ) : null}
        </Card>
      )}
    </div>
  );
}
