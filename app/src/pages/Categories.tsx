import { Search } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useSearchParams } from 'react-router-dom';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Checkbox } from '@/components/ui/Checkbox';
import { MOCK_CATEGORY_FILES, MOCK_CATEGORY_TILES } from '@/data/mockData';
import { formatBytes, formatRelativeTime, truncateMiddle } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';

const SEVEN_DAYS_MS = 7 * 86_400_000;
const HUNDRED_MB = 100 * 1024 * 1024;

export function Categories() {
  const { t } = useTranslation();
  const [searchParams, setSearchParams] = useSearchParams();
  const lang = useSettingsStore((s) => s.language);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const toggleItem = useSelectionStore((s) => s.toggleItem);
  const selectItems = useSelectionStore((s) => s.selectItems);

  const initialCat = searchParams.get('cat') ?? 'All';
  const [activeCat, setActiveCat] = useState<string>(initialCat);
  const [query, setQuery] = useState('');
  const [sizeFilter, setSizeFilter] = useState<'all' | 'large' | 'recent'>('all');

  useEffect(() => {
    const param = searchParams.get('cat');
    if (param) setActiveCat(param);
  }, [searchParams]);

  const catList = [
    { id: 'All', labelKey: 'cat.All', bytes: MOCK_CATEGORY_TILES.reduce((s, c) => s + c.bytes, 0) },
    ...MOCK_CATEGORY_TILES.filter((c) => c.id !== 'LargeFiles' && c.id !== 'Duplicates'),
  ];

  const now = Date.now();
  const filtered = MOCK_CATEGORY_FILES.filter((file) => {
    if (activeCat !== 'All' && file.category !== activeCat) return false;
    if (query && !file.name.toLowerCase().includes(query.toLowerCase()) && !file.path.toLowerCase().includes(query.toLowerCase())) {
      return false;
    }
    if (sizeFilter === 'large' && file.sizeOnDisk < HUNDRED_MB) return false;
    if (sizeFilter === 'recent' && now - file.modified > SEVEN_DAYS_MS) return false;
    return true;
  });

  const handleSelectCat = (id: string) => {
    setActiveCat(id);
    if (id === 'All') setSearchParams({});
    else setSearchParams({ cat: id });
  };

  return (
    <div className="grid grid-cols-1 lg:grid-cols-4 gap-4">
      <Card className="p-2 h-fit space-y-1">
        {catList.map((cat) => (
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
            <span className="text-xs tabular-nums">{formatBytes(cat.bytes)}</span>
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
                filtered.map((f) => ({
                  id: f.id,
                  name: f.name,
                  path: f.path,
                  sizeOnDisk: f.sizeOnDisk,
                  safety: f.safety,
                }))
              )
            }
          >
            {t('categoriesPage.selectVisible')}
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
              </tr>
            </thead>
            <tbody className="divide-y divide-border">
              {filtered.map((file) => {
                const isNew = now - file.modified < SEVEN_DAYS_MS;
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
                            sizeOnDisk: file.sizeOnDisk,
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
                      <SizeText bytes={file.sizeOnDisk} />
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
