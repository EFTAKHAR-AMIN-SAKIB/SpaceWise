import { Copy } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Checkbox } from '@/components/ui/Checkbox';
import { MOCK_DUPLICATES } from '@/data/mockData';
import { formatBytes, formatRelativeTime, truncateMiddle } from '@/lib/format';
import { useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';
import type { DuplicateGroup } from '@/types/models';

export function Duplicates() {
  const { t } = useTranslation();
  const lang = useSettingsStore((s) => s.language);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const toggleItem = useSelectionStore((s) => s.toggleItem);
  const selectItems = useSelectionStore((s) => s.selectItems);
  const deselectItems = useSelectionStore((s) => s.deselectItems);

  const selectExtras = (group: DuplicateGroup, keep: 'newest' | 'oldest') => {
    const sorted = [...group.copies].sort((a, b) =>
      keep === 'newest' ? b.modified - a.modified : a.modified - b.modified
    );
    const [keeper, ...extras] = sorted;
    if (keeper) deselectItems([keeper.itemId]);
    selectItems(
      extras.map((c) => ({
        id: c.itemId,
        name: c.name,
        path: c.path,
        sizeOnDisk: group.sizeEach,
        safety: 'review',
      }))
    );
  };

  return (
    <div className="space-y-4">
      <p className="text-sm text-muted">{t('duplicates.subtitle')}</p>

      {MOCK_DUPLICATES.map((group) => (
        <Card key={group.id} className="p-0 overflow-hidden">
          <div className="flex flex-wrap items-center gap-3 px-4 py-3 border-b border-border">
            <Copy className="w-4 h-4 text-brand shrink-0" />
            <div className="flex-1 min-w-0">
              <div className="font-semibold text-sm">
                {t('duplicates.each', {
                  size: formatBytes(group.sizeEach),
                  count: group.copies.length,
                })}
              </div>
              <div className="text-xs text-muted">BLAKE3 · {group.hashPreview}</div>
            </div>
            <Button size="sm" onClick={() => selectExtras(group, 'newest')}>
              {t('duplicates.keepNewest')}
            </Button>
            <Button size="sm" onClick={() => selectExtras(group, 'oldest')}>
              {t('duplicates.keepOldest')}
            </Button>
          </div>

          <div className="divide-y divide-border">
            {group.copies.map((copy) => (
              <div key={copy.itemId} className="flex items-center gap-3 px-4 py-2.5 text-[13px]">
                <Checkbox
                  checked={Boolean(selectedItems[copy.itemId])}
                  ariaLabel={copy.name}
                  onToggle={() =>
                    toggleItem({
                      id: copy.itemId,
                      name: copy.name,
                      path: copy.path,
                      sizeOnDisk: group.sizeEach,
                      safety: 'review',
                    })
                  }
                />
                <span className="font-medium truncate max-w-[240px]">{copy.name}</span>
                <span className="flex-1 text-xs text-muted truncate">
                  {truncateMiddle(copy.path, 62)}
                </span>
                <span className="text-xs text-muted whitespace-nowrap">
                  {formatRelativeTime(copy.modified, lang)}
                </span>
                <SizeText bytes={group.sizeEach} className="min-w-[70px] text-right" />
              </div>
            ))}
          </div>
        </Card>
      ))}
    </div>
  );
}
