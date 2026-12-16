import { Copy, ExternalLink, Loader2, Play, Search } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { EmptyState } from '@/components/EmptyState';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Checkbox } from '@/components/ui/Checkbox';
import { cancelDuplicates, findDuplicates, openInExplorer } from '@/lib/api';
import { subscribeDupProgress } from '@/lib/events';
import { formatBytes, formatCount, formatRelativeTime, truncateMiddle } from '@/lib/format';
import { useScanStore } from '@/stores/scanStore';
import { useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';
import type { DuplicateGroupDto, DuplicateProgress } from '@/types/generated';

export function Duplicates() {
  const { t } = useTranslation();
  const lang = useSettingsStore((s) => s.language);
  const sandboxMode = useSettingsStore((s) => s.sandboxMode);
  const summary = useScanStore((s) => s.summary);
  const startScan = useScanStore((s) => s.startScan);
  const startSandboxScan = useScanStore((s) => s.startSandboxScan);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const toggleItem = useSelectionStore((s) => s.toggleItem);
  const selectItems = useSelectionStore((s) => s.selectItems);
  const deselectItems = useSelectionStore((s) => s.deselectItems);

  const [minMb, setMinMb] = useState(1);
  const [groups, setGroups] = useState<DuplicateGroupDto[]>([]);
  const [searching, setSearching] = useState(false);
  const [progress, setProgress] = useState<DuplicateProgress | null>(null);

  useEffect(() => {
    setGroups([]);
  }, [summary?.scan_id]);

  if (!summary) {
    return (
      <EmptyState
        icon={<Copy className="w-6 h-6" />}
        title={t('app.noScanTitle')}
        description={t('app.noScanDesc')}
        action={
          <div className="flex gap-2.5">
            <Button variant="primary" onClick={() => void startScan('full')}>
              <Play className="w-4 h-4" />
              {t('app.runFullScan')}
            </Button>
            {sandboxMode ? (
              <Button variant="secondary" onClick={() => void startSandboxScan()}>
                {t('app.scanSandboxBtn')}
              </Button>
            ) : null}
          </div>
        }
      />
    );
  }

  const handleSearch = async () => {
    setSearching(true);
    setProgress(null);
    const unlisten = await subscribeDupProgress((p) => {
      if (p.scan_id === summary.scan_id) setProgress(p);
    });
    try {
      const res = await findDuplicates(summary.scan_id, Math.max(1, minMb) * 1024 * 1024);
      setGroups(res);
    } finally {
      unlisten();
      setSearching(false);
      setProgress(null);
    }
  };

  const selectExtras = (group: DuplicateGroupDto, keep: 'newest' | 'oldest') => {
    const sorted = [...group.copies].sort((a, b) =>
      keep === 'newest' ? b.modified - a.modified : a.modified - b.modified
    );
    const [keeper, ...extras] = sorted;
    if (keeper) deselectItems([keeper.item_id]);
    selectItems(
      extras.map((c) => ({
        id: c.item_id,
        name: c.name,
        path: c.path,
        sizeOnDisk: group.size_each,
        safety: c.safety,
      }))
    );
  };

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <p className="text-sm text-muted">{t('duplicates.subtitle')}</p>

        <div className="flex items-center gap-2">
          <span className="text-xs text-muted">{t('duplicates.minSizeMb')}</span>
          <input
            type="number"
            min={1}
            value={minMb}
            onChange={(e) => setMinMb(Number(e.target.value) || 1)}
            className="w-20 px-2.5 py-1.5 rounded-btn bg-surface border border-border text-xs text-text"
          />
          {searching ? (
            <Button
              size="sm"
              variant="secondary"
              onClick={() => void cancelDuplicates(summary.scan_id)}
            >
              {t('app.cancel')}
            </Button>
          ) : (
            <Button size="sm" variant="primary" onClick={() => void handleSearch()}>
              <Search className="w-3.5 h-3.5" />
              {t('duplicates.findBtn')}
            </Button>
          )}
        </div>
      </div>

      {searching ? (
        <Card className="flex items-center gap-3 text-sm">
          <Loader2 className="w-4 h-4 text-brand animate-spin shrink-0" />
          <span>{t('duplicates.searching')}</span>
          {progress ? (
            <span className="text-xs text-muted ml-auto tabular-nums">
              {progress.stage} · {progress.done} / {progress.total}
            </span>
          ) : null}
        </Card>
      ) : null}

      {!searching && groups.length === 0 ? (
        <EmptyState
          icon={<Copy className="w-6 h-6" />}
          title={t('duplicates.emptyTitle')}
          description={t('duplicates.emptyDesc')}
        />
      ) : (
        groups.map((group) => (
          <Card key={group.hash} className="p-0 overflow-hidden">
            <div className="flex flex-wrap items-center gap-3 px-4 py-3 border-b border-border">
              <Copy className="w-4 h-4 text-brand shrink-0" />
              <div className="flex-1 min-w-0">
                <div className="font-semibold text-sm">
                  {t('duplicates.each', {
                    size: formatBytes(group.size_each),
                    formattedCount: formatCount(group.copies.length, lang),
                  })}
                </div>
                <div className="text-xs text-muted">
                  BLAKE3 · {group.hash.slice(0, 14)}…
                </div>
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
                <div key={copy.item_id} className="flex items-center gap-3 px-4 py-2.5 text-[13px]">
                  <Checkbox
                    checked={Boolean(selectedItems[copy.item_id])}
                    ariaLabel={copy.name}
                    onToggle={() =>
                      toggleItem({
                        id: copy.item_id,
                        name: copy.name,
                        path: copy.path,
                        sizeOnDisk: group.size_each,
                        safety: copy.safety,
                      })
                    }
                  />
                  <span className="font-medium truncate max-w-[240px]">{copy.name}</span>
                  <span className="flex-1 text-xs text-muted truncate" title={copy.path}>
                    {truncateMiddle(copy.path, 62)}
                  </span>
                  <span className="text-xs text-muted whitespace-nowrap">
                    {formatRelativeTime(copy.modified, lang)}
                  </span>
                  <SizeText bytes={group.size_each} className="min-w-[70px] text-right" />
                  <Button
                    size="sm"
                    variant="ghost"
                    onClick={() => void openInExplorer(summary.scan_id, copy.item_id)}
                  >
                    <ExternalLink className="w-3.5 h-3.5" />
                  </Button>
                </div>
              ))}
            </div>
          </Card>
        ))
      )}
    </div>
  );
}
