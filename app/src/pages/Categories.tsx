import { Boxes, ExternalLink, Play, Search } from 'lucide-react';
import { useEffect, useState } from 'react';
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

const SEVEN_DAYS_MS = 7 * 86_400_000;
const HUNDRED_MB = 100 * 1024 * 1024;

export function Categories() {
  const { t } = useTranslation();
  const [searchParams, setSearchParams] = useSearchParams();
  const lang = useSettingsStore((s) => s.language);
  const summary = useScanStore((s) => s.summary);
  const startScan = useScanStore((s) => s.startScan);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const toggleItem = useSelectionStore((s) => s.toggleItem);
  const selectItems = useSelectionStore((s) => s.selectItems);

  const initialCat = (searchParams.get('cat') as 'All' | Category | null) ?? 'All';
  const [activeCat, setActiveCat] = useState<'All' | Category>(initialCat);
  const [query, setQuery] = useState('');
  const [sizeFilter, setSizeFilter] = useState<'all' | 'large' | 'recent'>('all');
  const [items, setItems] = useState<Item[]>([]);
  const [total, setTotal] = useState(0);

  useEffect(() => {
    const param = searchParams.get('cat') as 'All' | Category | null;
    if (param) setActiveCat(param);
  }, [searchParams]);

  useEffect(() => {
    if (!summary) return;
    let cancelled = false;
    void getItems(
      summary.scan_id,
      {
        rule_id: null,
        category: activeCat === 'All' ? null : activeCat,
        safety: null,
        min_size: sizeFilter === 'large' ? HUNDRED_MB : null,
        older_than_days: null,
        path_prefix: null,
        search: query.trim() || null,
      },
      'size_desc',
      0,
      100
    )
      .then((res) => {
        if (!cancelled) {
          const now = Date.now();
          const list =
            sizeFilter === 'recent'
              ? res.items.filter((i) => now - i.modified <= SEVEN_DAYS_MS)
              : res.items;
          setItems(list);
          setTotal(res.total);
        }
      })
      .catch(() => {});

    return () => {
      cancelled = true;
    };
  }, [summary, activeCat, query, sizeFilter]);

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
    if (id === 'All') setSearchParams({});
    else setSearchParams({ cat: id });
  };

  const now = Date.now();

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
        <Card className="p-3 flex flex-wrap items-center gap-3">
          <div className="relative flex-1 min-w-[200px]">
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

          <Button
            size="sm"
            onClick={() =>
              selectItems(
                items.map((f) => ({
                  id: f.id,
                  name: f.name,
                  path: f.path,
                  sizeOnDisk: f.size_on_disk,
                  safety: f.safety,
                }))
              )
            }
          >
            {t('categoriesPage.selectVisible')} ({total})
          </Button>
        </Card>

        <Card className="p-0 overflow-hidden">
          <table className="w-full border-collapse text-[13px]">
            <thead>
              <tr className="border-b border-border text-xs text-muted">
                <th className="py-2.5 px-3 w-9" />
                <th className="py-2.5 px-3 text-left font-medium">{t('categoriesPage.colName')}</th>
                <th className="py-2.5 px-3 text-left font-medium">{t('categoriesPage.colModified')}</th>
                <th className="py-2.5 px-3 text-left font-medium">{t('categoriesPage.colSafety')}</th>
                <th className="py-2.5 px-3 text-right font-medium">{t('categoriesPage.colSize')}</th>
                <th className="py-2.5 px-3 w-10" />
              </tr>
            </thead>
            <tbody className="divide-y divide-border">
              {items.map((file) => {
                const isNew = file.modified > 0 && now - file.modified < SEVEN_DAYS_MS;
                return (
                  <tr key={file.id} className="hover:bg-surface-2/40">
                    <td className="py-2.5 px-3">
                      <Checkbox
                        checked={Boolean(selectedItems[file.id])}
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
                    </td>
                    <td className="py-2.5 px-3">
                      <div className="flex items-center gap-2 font-medium">
                        <span>{file.name}</span>
                        {isNew ? (
                          <span className="px-1.5 py-0.5 rounded bg-brand/15 text-brand text-[10.5px] font-semibold">
                            {t('categoriesPage.newBadge')}
                          </span>
                        ) : null}
                      </div>
                      <div className="text-xs text-muted" title={file.path}>
                        {truncateMiddle(file.path, 62)}
                      </div>
                    </td>
                    <td className="py-2.5 px-3 text-muted whitespace-nowrap">
                      {formatRelativeTime(file.modified, lang)}
                    </td>
                    <td className="py-2.5 px-3">
                      <SafetyBadge safety={file.safety} />
                    </td>
                    <td className="py-2.5 px-3 text-right">
                      <SizeText bytes={file.size_on_disk} />
                    </td>
                    <td className="py-2.5 px-3 text-right">
                      <Button
                        size="sm"
                        variant="ghost"
                        onClick={() => void openInExplorer(summary.scan_id, file.id)}
                      >
                        <ExternalLink className="w-3.5 h-3.5" />
                      </Button>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </Card>
      </div>
    </div>
  );
}
