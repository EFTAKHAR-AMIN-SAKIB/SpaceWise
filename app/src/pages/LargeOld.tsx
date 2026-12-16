import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Card } from '@/components/ui/Card';
import { Checkbox } from '@/components/ui/Checkbox';
import { MOCK_CATEGORY_FILES } from '@/data/mockData';
import { formatRelativeTime, truncateMiddle } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';

export function LargeOld() {
  const { t } = useTranslation();
  const lang = useSettingsStore((s) => s.language);
  const largeFileMinMb = useSettingsStore((s) => s.largeFileMinMb);
  const oldFileDays = useSettingsStore((s) => s.oldFileDays);
  const setLargeFileMinMb = useSettingsStore((s) => s.setLargeFileMinMb);
  const setOldFileDays = useSettingsStore((s) => s.setOldFileDays);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const toggleItem = useSelectionStore((s) => s.toggleItem);

  const [tab, setTab] = useState<'large' | 'old'>('large');
  const now = Date.now();

  const items = MOCK_CATEGORY_FILES.filter((file) => {
    if (tab === 'large') {
      return file.sizeOnDisk >= largeFileMinMb * 1024 * 1024;
    }
    return now - file.modified >= oldFileDays * 86_400_000;
  });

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
                  sizeOnDisk: item.sizeOnDisk,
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
            <SizeText bytes={item.sizeOnDisk} className="min-w-[78px] text-right text-sm" />
          </div>
        ))}
      </Card>
    </div>
  );
}
