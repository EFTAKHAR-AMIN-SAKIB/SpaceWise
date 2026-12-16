import { useVirtualizer } from '@tanstack/react-virtual';
import { Boxes, ExternalLink, Info, Play, Search } from 'lucide-react';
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
import { formatBytes, formatRelativeTime, truncateMiddle } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useScanStore } from '@/stores/scanStore';
import { useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';
import { useUiStore } from '@/stores/uiStore';
import type { Category, Item } from '@/types/generated';

const CATEGORY_LIST: { id: 'All' | Category; labelKey: string }[] = [
  { id: 'All', labelKey: 'cat.All' },
  { id: 'Screenshots', labelKey: 'cat.Screenshots' },
  { id: 'Downloads', labelKey: 'cat.Downloads' },
  { id: 'Videos', labelKey: 'cat.Videos' },
  { id: 'Photos', labelKey: 'cat.Photos' },
  { id: 'Installers', labelKey: 'cat.Installers' },
  { id: 'Archives', labelKey: 'cat.Archives' },
  { id: 'Documents', labelKey: 'cat.Documents' },
  { id: 'Audio', labelKey: 'cat.Audio' },
  { id: 'DiskImages', labelKey: 'cat.DiskImages' },
];

type DownloadsSub = 'all' | 'Installers' | 'Archives' | 'DiskImages' | 'Downloads';

const SEVEN_DAYS_MS = 7 * 86_400_000;
const HUNDRED_MB = 100 * 1024 * 1024;
const PAGE_SIZE = 150;

export function Categories() {
  const { t } = useTranslation();
  const [searchParams, setSearchParams] = useSearchParams();
  const lang = useSettingsStore((s) => s.language);
  const summary = useScanStore((s) => s.summary);
  const scanRevision = useScanStore((s) => s.scanRevision);
  const startScan = useScanStore((s) => s.startScan);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const toggleItem = useSelectionStore((s) => s.toggleItem);
  const selectItems = useSelectionStore((s) => s.selectItems);
  const openDrawer = useUiStore((s) => s.openDrawer);

  const initialCat = (searchParams.get('cat') as 'All' | Category | null) ?? 'All';
  const [activeCat, setActiveCat] = useState<'All' | Category>(initialCat);
  const [downloadsSub, setDownloadsSub] = useState<DownloadsSub>('all');
  const [query, setQuery] = useState('');
  const [sizeFilter, setSizeFilter] = useState<'all' | 'large' | 'recent'>('all');
  const [sort, setSort] = useState('size_desc');
  const [items, setItems] = useState<Item[]>([]);
  const [total, setTotal] = useState(0);
  const [page, setPage] = useState(0);
  const scrollRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const param = searchParams.get('cat') as 'All' | Category | null;
    if (param) {
      setActiveCat(param);
      setDownloadsSub('all');
    }
  }, [searchParams]);

  const effectiveCategory: Category | null =
    activeCat === 'Downloads' && downloadsSub !== 'all'
      ? downloadsSub
      : activeCat === 'All'
        ? null
        : activeCat;

  const loadPage = async (targetPage: number, append: boolean) => {
    if (!summary) return;
    const res = await getItems(
      summary.scan_id,
      {
        rule_id: null,
        category: effectiveCategory,
        safety: null,
        min_size: sizeFilter === 'large' ? HUNDRED_MB : null,
        older_than_days: null,
        path_prefix: null,
        search:
          activeCat === 'Downloads' && downloadsSub !== 'all'
            ? query.trim() || '\\downloads\\'
            : query.trim() || null,
      },
      sort,
      targetPage,
      PAGE_SIZE
    );

    const now = Date.now();
    const list =
      sizeFilter === 'recent'
        ? res.items.filter((i) => now - i.modified <= SEVEN_DAYS_MS)
        : res.items;

    setTotal(res.total);
    setPage(targetPage);
    setItems((prev) => (append ? [...prev, ...list] : list));
  };

  useEffect(() => {
    if (!summary) return;
    void loadPage(0, false);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [summary, scanRevision, activeCat, downloadsSub, query, sizeFilter, sort]);

  const rowVirtualizer = useVirtualizer({
    count: items.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => 58,
    overscan: 8,
  });

  if (!summary) {
    return (
      <EmptyState
        icon={<Boxes className="w-6 h-6" />}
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

  const getCategoryBytes = (id: 'All' | Category) => {
    if (id === 'All') return summary.total_on_disk;
    return summary.by_category.find((c) => c.category === id)?.bytes ?? 0;
  };

  const handleSelectCat = (id: 'All' | Category) => {
    setActiveCat(id);
    setDownloadsSub('all');
    if (id === 'All') setSearchParams({});
    else setSearchParams({ cat: id });
  };

  const now = Date.now();

  const handleSelectVisibleSafeOld = () => {
    const eligible = items.filter(
      (f) =>
        f.safety !== 'locked' &&
        f.safety !== 'not_recommended' &&
        now - f.modified >= SEVEN_DAYS_MS
    );
    selectItems(
      eligible.map((f) => ({
        id: f.id,
        name: f.name,
        path: f.path,
        sizeOnDisk: f.size_on_disk,
        safety: f.safety,
      }))
    );
  };

  return (
    <div className="grid grid-cols-1 lg:grid-cols-4 gap-4">
      <Card className="p-2 h-fit space-y-1">
        {CATEGORY_LIST.map((cat) => (
          <button
            key={cat.id}
            type="button"
            onClick={() => handleSelectCat(cat.id)}
            className={cn(
              'w-full flex items-center justify-between px-3 py-2 rounded-btn text-sm transition-colors',
              activeCat === cat.id
                ? 'bg-brand/12 text-brand font-medium'
                : 'text-muted hover:bg-surface-2 hover:text-text'
            )}
          >
            <span>{t(cat.labelKey)}</span>
            <span className="text-xs tabular-nums">{formatBytes(getCategoryBytes(cat.id))}</span>
          </button>
        ))}
      </Card>

      <div className="lg:col-span-3 space-y-3">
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
                className={cn(
                  'px-3 py-1 rounded-full border text-xs transition-colors',
                  downloadsSub === sub
                    ? 'border-brand text-brand bg-brand/10'
                    : 'border-border text-muted hover:text-text'
                )}
              >
                {t(key)}
              </button>
            ))}
          </div>
        ) : null}

        <Card className="p-3 flex flex-wrap items-center gap-3">
          <div className="relative flex-1 min-w-[180px]">
            <Search className="w-4 h-4 text-muted absolute left-3 top-1/2 -translate-y-1/2" />
            <input
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder={t('categoriesPage.searchPlaceholder')}
              className="w-full pl-9 pr-3 py-1.5 rounded-btn bg-bg border border-border text-sm text-text"
            />
          </div>

          <select
            value={sizeFilter}
            onChange={(e) => setSizeFilter(e.target.value as 'all' | 'large' | 'recent')}
            className="px-3 py-1.5 rounded-btn bg-bg border border-border text-xs text-text"
          >
            <option value="all">{t('categoriesPage.allTypes')}</option>
            <option value="large">{t('categoriesPage.onlyLarge')}</option>
            <option value="recent">{t('categoriesPage.onlyRecent')}</option>
          </select>

          <select
            value={sort}
            onChange={(e) => setSort(e.target.value)}
            className="px-3 py-1.5 rounded-btn bg-bg border border-border text-xs text-text"
          >
            <option value="size_desc">{t('categoriesPage.sortSizeDesc')}</option>
            <option value="size_asc">{t('categoriesPage.sortSizeAsc')}</option>
            <option value="modified_desc">{t('categoriesPage.sortDateDesc')}</option>
            <option value="name_asc">{t('categoriesPage.sortNameAsc')}</option>
          </select>

          <Button size="sm" onClick={handleSelectVisibleSafeOld} title={t('categoriesPage.skipNewHint')}>
            {t('categoriesPage.selectVisible')} ({total})
          </Button>
        </Card>

        <Card className="p-0 overflow-hidden">
          <div ref={scrollRef} className="max-h-[500px] overflow-y-auto">
            <div
              style={{
                height: `${rowVirtualizer.getTotalSize()}px`,
                position: 'relative',
              }}
            >
              {rowVirtualizer.getVirtualItems().map((vRow) => {
                const file = items[vRow.index];
                if (!file) return null;
                const isNew = file.modified > 0 && now - file.modified < SEVEN_DAYS_MS;
                const isLocked = file.flags.locked || file.safety === 'locked';

                return (
                  <div
                    key={file.id}
                    style={{
                      position: 'absolute',
                      top: 0,
                      left: 0,
                      width: '100%',
                      height: `${vRow.size}px`,
                      transform: `translateY(${vRow.start}px)`,
                    }}
                    className="flex items-center gap-3 px-3 border-b border-border hover:bg-surface-2/40 text-[13px]"
                  >
                    <Checkbox
                      checked={Boolean(selectedItems[file.id])}
                      locked={isLocked}
                      ariaLabel={file.name}
                      onToggle={() =>
                        toggleItem({
                          id: file.id,
                          name: file.name,
                          path: file.path,
                          sizeOnDisk: file.size_on_disk,
                          safety: file.safety,
                        })
                      }
                    />
                    <div className="flex-1 min-w-0">
                      <div className="flex items-center gap-2 font-medium">
                        <span className="truncate">{file.name}</span>
                        {isNew ? (
                          <span className="px-1.5 py-0.5 rounded bg-brand/15 text-brand text-[10.5px] font-semibold">
                            {t('categoriesPage.newBadge')}
                          </span>
                        ) : null}
                      </div>
                      <div className="text-xs text-muted truncate" title={file.path}>
                        {truncateMiddle(file.path, 62)}
                      </div>
                    </div>
                    <span className="text-xs text-muted whitespace-nowrap">
                      {formatRelativeTime(file.modified, lang)}
                    </span>
                    <SafetyBadge safety={file.safety} />
                    <SizeText bytes={file.size_on_disk} className="min-w-[74px] text-right" />
                    <Button
                      size="sm"
                      variant="ghost"
                      onClick={() => void openInExplorer(summary.scan_id, file.id)}
                    >
                      <ExternalLink className="w-3.5 h-3.5" />
                    </Button>
                    <Button
                      size="sm"
                      variant="ghost"
                      onClick={() =>
                        openDrawer({
                          title: file.name,
                          safety: file.safety,
                          why: 'Categorized personal or user file discovered on disk.',
                          impact: 'Deleting moves this file to the Recycle Bin.',
                          undo: 'Restore from the Windows Recycle Bin.',
                          path: file.path,
                          sizeOnDisk: file.size_on_disk,
                          scanId: summary.scan_id,
                          itemId: file.id,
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
    </div>
  );
}
