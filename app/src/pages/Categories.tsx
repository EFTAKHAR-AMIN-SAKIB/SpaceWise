import { useVirtualizer } from '@tanstack/react-virtual';
import { Boxes, CheckCheck, Loader2, Search, SearchX } from 'lucide-react';
import { useEffect, useMemo, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useSearchParams } from 'react-router-dom';
import { EmptyState } from '@/components/EmptyState';
import { ErrorState } from '@/components/ErrorState';
import { ItemRow } from '@/components/ItemRow';
import { NoScanState } from '@/components/NoScanState';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { useItemSelect } from '@/hooks/useItemSelect';
import { usePagedItems } from '@/hooks/usePagedItems';
import { openInExplorer } from '@/lib/api';
import { formatBytes } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useScanStore } from '@/stores/scanStore';
import { useSelectionStore } from '@/stores/selectionStore';
import { useUiStore } from '@/stores/uiStore';
import type { Category, Item } from '@/types/generated';

const CATEGORY_LIST: ('All' | Category)[] = [
  'All',
  'Screenshots',
  'Downloads',
  'Videos',
  'Photos',
  'Installers',
  'Archives',
  'Documents',
  'Audio',
  'DiskImages',
];

type DownloadsSub = 'all' | 'Installers' | 'Archives' | 'DiskImages' | 'Downloads';

const SEVEN_DAYS_MS = 7 * 86_400_000;
const HUNDRED_MB = 100 * 1024 * 1024;

function useDebounced<T>(value: T, ms: number): T {
  const [debounced, setDebounced] = useState(value);
  useEffect(() => {
    const id = window.setTimeout(() => setDebounced(value), ms);
    return () => window.clearTimeout(id);
  }, [value, ms]);
  return debounced;
}

export function Categories() {
  const { t } = useTranslation();
  const [searchParams, setSearchParams] = useSearchParams();
  const summary = useScanStore((s) => s.summary);
  const scanRevision = useScanStore((s) => s.scanRevision);
  const selectItems = useSelectionStore((s) => s.selectItems);
  const openDrawer = useUiStore((s) => s.openDrawer);
  const { toggle, selectedItems } = useItemSelect();

  const catParam = searchParams.get('cat') as Category | null;
  const activeCat: 'All' | Category = catParam && CATEGORY_LIST.includes(catParam) ? catParam : 'All';
  const [downloadsSub, setDownloadsSub] = useState<DownloadsSub>('all');
  const [query, setQuery] = useState('');
  const debouncedQuery = useDebounced(query.trim(), 250);
  const [sizeFilter, setSizeFilter] = useState<'all' | 'large' | 'recent'>('all');
  const [sort, setSort] = useState('size_desc');
  const scrollRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    setDownloadsSub('all');
  }, [activeCat]);

  const effectiveCategory: Category | null =
    activeCat === 'Downloads' && downloadsSub !== 'all' ? downloadsSub : activeCat === 'All' ? null : activeCat;

  const { items: rawItems, total, loading, error, loadMore, hasMore } = usePagedItems({
    scanId: summary?.scan_id ?? null,
    revision: scanRevision,
    sort: sizeFilter === 'recent' ? 'modified_desc' : sort,
    filter: {
      category: effectiveCategory,
      min_size: sizeFilter === 'large' ? HUNDRED_MB : null,
      search:
        activeCat === 'Downloads' && downloadsSub !== 'all'
          ? debouncedQuery || '\\downloads\\'
          : debouncedQuery || null,
    },
  });

  const now = Date.now();
  const items = useMemo(
    () => (sizeFilter === 'recent' ? rawItems.filter((i) => now - i.modified <= SEVEN_DAYS_MS) : rawItems),
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [rawItems, sizeFilter]
  );

  const eligibleVisible = items.filter(
    (f) => f.safety !== 'locked' && f.safety !== 'not_recommended' && !f.flags.locked && now - f.modified >= SEVEN_DAYS_MS
  );

  const rowVirtualizer = useVirtualizer({
    count: items.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => 56,
    overscan: 8,
  });

  if (!summary) return <NoScanState icon={<Boxes className="w-6 h-6" />} />;

  const getCategoryBytes = (id: 'All' | Category) => {
    if (id === 'All') return summary.by_category.reduce((sum, c) => sum + c.bytes, 0);
    return summary.by_category.find((c) => c.category === id)?.bytes ?? 0;
  };

  const showInfo = (file: Item) =>
    openDrawer({
      title: file.name,
      safety: file.safety,
      why: t('categoriesPage.drawerWhy'),
      impact: t('categoriesPage.drawerImpact'),
      undo: t('categoriesPage.drawerUndo'),
      path: file.path,
      sizeOnDisk: file.size_on_disk,
      scanId: summary.scan_id,
      itemId: file.id,
    });

  return (
    <div className="grid grid-cols-1 lg:grid-cols-[220px_1fr] gap-5">
      <nav className="space-y-0.5 h-fit lg:sticky lg:top-0" aria-label={t('nav.categories')}>
        {CATEGORY_LIST.map((cat) => (
          <button
            key={cat}
            type="button"
            onClick={() => setSearchParams(cat === 'All' ? {} : { cat })}
            className={cn(
              'w-full flex items-center justify-between gap-2 px-3 h-9 rounded-btn text-[13.5px] transition-colors',
              activeCat === cat
                ? 'bg-surface text-text font-semibold border border-border'
                : 'text-muted hover:bg-surface hover:text-text border border-transparent'
            )}
          >
            <span className="truncate">{t(`cat.${cat}`)}</span>
            <span className="text-xs tabular-nums text-faint">{formatBytes(getCategoryBytes(cat))}</span>
          </button>
        ))}
      </nav>

      <div className="space-y-3 min-w-0">
        {activeCat === 'Downloads' ? (
          <div className="flex flex-wrap gap-2">
            {(
              [
                ['all', 'categoriesPage.downloadsAll'],
                ['Installers', 'categoriesPage.downloadsInstallers'],
                ['Archives', 'categoriesPage.downloadsArchives'],
                ['DiskImages', 'categoriesPage.downloadsDiskImages'],
                ['Downloads', 'categoriesPage.downloadsOther'],
              ] as const
            ).map(([sub, key]) => (
              <button
                key={sub}
                type="button"
                onClick={() => setDownloadsSub(sub)}
                className={cn('chip', downloadsSub === sub && 'chip-active')}
              >
                {t(key)}
              </button>
            ))}
          </div>
        ) : null}

        <div className="flex flex-wrap items-center gap-2">
          <div className="relative flex-1 min-w-[200px]">
            <Search className="w-4 h-4 text-faint absolute left-3 top-1/2 -translate-y-1/2" />
            <input
              type="search"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder={t('categoriesPage.searchPlaceholder')}
              className="field w-full pl-9"
            />
          </div>

          <select
            value={sizeFilter}
            onChange={(e) => setSizeFilter(e.target.value as 'all' | 'large' | 'recent')}
            className="field text-xs h-[34px]"
            aria-label={t('categoriesPage.filterLabel')}
          >
            <option value="all">{t('categoriesPage.allTypes')}</option>
            <option value="large">{t('categoriesPage.onlyLarge')}</option>
            <option value="recent">{t('categoriesPage.onlyRecent')}</option>
          </select>

          <select
            value={sort}
            onChange={(e) => setSort(e.target.value)}
            disabled={sizeFilter === 'recent'}
            className="field text-xs h-[34px] disabled:opacity-50"
            aria-label={t('categoriesPage.sortLabel')}
          >
            <option value="size_desc">{t('categoriesPage.sortSizeDesc')}</option>
            <option value="size_asc">{t('categoriesPage.sortSizeAsc')}</option>
            <option value="modified_desc">{t('categoriesPage.sortDateDesc')}</option>
            <option value="modified_asc">{t('categoriesPage.sortDateAsc')}</option>
            <option value="name_asc">{t('categoriesPage.sortNameAsc')}</option>
          </select>

          <Button
            size="sm"
            className="h-[34px]"
            disabled={eligibleVisible.length === 0}
            onClick={() =>
              selectItems(
                eligibleVisible.map((f) => ({
                  id: f.id,
                  name: f.name,
                  path: f.path,
                  sizeOnDisk: f.size_on_disk,
                  safety: f.safety,
                }))
              )
            }
            title={t('categoriesPage.skipNewHint')}
          >
            <CheckCheck className="w-3.5 h-3.5" />
            {t('categoriesPage.selectVisible', { count: eligibleVisible.length })}
          </Button>
        </div>

        {error ? <ErrorState title={t('errors.load')} message={error} /> : null}

        {!loading && items.length === 0 ? (
          <EmptyState
            icon={<SearchX className="w-6 h-6" />}
            title={t('categoriesPage.emptyTitle')}
            description={t('categoriesPage.emptyDesc')}
          />
        ) : (
          <Card className="p-0 overflow-hidden">
            <div className="flex items-center justify-between px-4 py-2 border-b border-border text-xs text-muted">
              <span>{t('categoriesPage.showing', { shown: items.length, total })}</span>
              {loading ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : null}
            </div>
            <div ref={scrollRef} className="max-h-[560px] overflow-y-auto">
              <div style={{ height: `${rowVirtualizer.getTotalSize()}px`, position: 'relative' }}>
                {rowVirtualizer.getVirtualItems().map((vRow) => {
                  const file = items[vRow.index];
                  if (!file) return null;
                  const isNew = file.modified > 0 && now - file.modified < SEVEN_DAYS_MS;
                  return (
                    <ItemRow
                      key={file.id}
                      item={file}
                      checked={Boolean(selectedItems[file.id])}
                      onToggle={() => toggle(file)}
                      onOpen={() => void openInExplorer(summary.scan_id, file.id)}
                      onInfo={() => showInfo(file)}
                      badge={
                        isNew ? (
                          <span className="px-1.5 py-[1px] rounded-[5px] bg-brand/12 text-brand text-[10.5px] font-semibold">
                            {t('categoriesPage.newBadge')}
                          </span>
                        ) : null
                      }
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
                  {t('app.loadMore')} ({rawItems.length} / {total})
                </Button>
              </div>
            ) : null}
          </Card>
        )}
      </div>
    </div>
  );
}
