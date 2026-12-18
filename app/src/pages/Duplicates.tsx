import { AlertTriangle, Copy, ExternalLink, Loader2, Search } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { create } from 'zustand';
import { EmptyState } from '@/components/EmptyState';
import { ErrorState } from '@/components/ErrorState';
import { NoScanState } from '@/components/NoScanState';
import { Notice } from '@/components/Notice';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Checkbox } from '@/components/ui/Checkbox';
import { NumberField } from '@/components/ui/NumberField';
import { cancelDuplicates, findDuplicates, openInExplorer } from '@/lib/api';
import { subscribeDupProgress } from '@/lib/events';
import { formatBytes, formatCount, formatRelativeTime, truncateMiddle } from '@/lib/format';
import { useScanStore } from '@/stores/scanStore';
import { useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';
import type { DuplicateGroupDto, DuplicateProgress } from '@/types/generated';

/** Keeps results while the user moves between pages; cleared when the scan changes. */
const useDupResults = create<{
  key: string | null;
  groups: DuplicateGroupDto[];
  searched: boolean;
  set: (key: string, groups: DuplicateGroupDto[]) => void;
}>((set) => ({
  key: null,
  groups: [],
  searched: false,
  set: (key, groups) => set({ key, groups, searched: true }),
}));

export function Duplicates() {
  const { t } = useTranslation();
  const lang = useSettingsStore((s) => s.language);
  const summary = useScanStore((s) => s.summary);
  const scanRevision = useScanStore((s) => s.scanRevision);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const toggleItem = useSelectionStore((s) => s.toggleItem);
  const selectItems = useSelectionStore((s) => s.selectItems);
  const deselectItems = useSelectionStore((s) => s.deselectItems);

  const resultKey = summary ? `${summary.scan_id}:${scanRevision}` : null;
  const stored = useDupResults();
  const groups = stored.key === resultKey ? stored.groups : [];
  const searched = stored.key === resultKey && stored.searched;

  const [minMb, setMinMb] = useState(1);
  const [searching, setSearching] = useState(false);
  const [progress, setProgress] = useState<DuplicateProgress | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setError(null);
  }, [resultKey]);

  if (!summary || !resultKey) return <NoScanState icon={<Copy className="w-6 h-6" />} />;

  const handleSearch = async () => {
    setSearching(true);
    setProgress(null);
    setError(null);
    const unlisten = await subscribeDupProgress((p) => {
      if (p.scan_id === summary.scan_id) setProgress(p);
    });
    try {
      const res = await findDuplicates(summary.scan_id, Math.max(1, minMb) * 1024 * 1024);
      stored.set(resultKey, res);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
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

  const wasted = groups.reduce((sum, g) => sum + g.size_each * Math.max(0, g.copies.length - 1), 0);
  const stageLabel = progress ? t(`duplicates.stage.${progress.stage}`, { defaultValue: progress.stage }) : '';

  return (
    <div className="space-y-4">
      <div className="flex flex-wrap items-center gap-3">
        <p className="text-[13px] text-muted flex-1 min-w-[260px]">{t('duplicates.subtitle')}</p>

        <div className="flex items-center gap-2">
          <span className="text-xs text-muted">{t('duplicates.minSizeMb')}</span>
          <NumberField value={minMb} min={1} suffix="MB" onCommit={setMinMb} className="w-24" />
          {searching ? (
            <Button variant="secondary" onClick={() => void cancelDuplicates(summary.scan_id)}>
              {t('app.cancel')}
            </Button>
          ) : (
            <Button variant="primary" onClick={() => void handleSearch()}>
              <Search className="w-4 h-4" />
              {searched ? t('duplicates.searchAgain') : t('duplicates.findBtn')}
            </Button>
          )}
        </div>
      </div>

      {error ? <ErrorState title={t('errors.duplicates')} message={error} /> : null}

      {searching ? (
        <Card className="flex items-center gap-3 text-sm">
          <Loader2 className="w-4 h-4 text-brand animate-spin shrink-0" />
          <span>{t('duplicates.searching')}</span>
          {progress ? (
            <span className="text-xs text-muted ml-auto tabular-nums">
              {stageLabel} · {formatCount(progress.done, lang)} / {formatCount(progress.total, lang)}
            </span>
          ) : null}
        </Card>
      ) : null}

      {!searching && groups.length > 0 ? (
        <Notice tone="calm">
          {t('duplicates.foundSummary', {
            groups: formatCount(groups.length, lang),
            size: formatBytes(wasted),
          })}
        </Notice>
      ) : null}

      {!searching && groups.length === 0 ? (
        <EmptyState
          icon={<Copy className="w-6 h-6" />}
          title={searched ? t('duplicates.emptyTitle') : t('duplicates.readyTitle')}
          description={searched ? t('duplicates.noneFoundDesc') : t('duplicates.emptyDesc')}
        />
      ) : (
        groups.map((group) => {
          const allSelected = group.copies.every((c) => Boolean(selectedItems[c.item_id]));
          return (
            <Card key={group.hash} className="p-0 overflow-hidden">
              <div className="flex flex-wrap items-center gap-3 px-4 py-3 border-b border-border">
                <div className="w-8 h-8 rounded-[9px] bg-brand/12 text-brand grid place-items-center shrink-0">
                  <Copy className="w-4 h-4" />
                </div>
                <div className="flex-1 min-w-0">
                  <div className="font-semibold text-sm truncate">{group.copies[0]?.name}</div>
                  <div className="text-xs text-muted">
                    {t('duplicates.each', {
                      size: formatBytes(group.size_each),
                      formattedCount: formatCount(group.copies.length, lang),
                    })}
                  </div>
                </div>
                <Button size="sm" onClick={() => selectExtras(group, 'newest')}>
                  {t('duplicates.keepNewest')}
                </Button>
                <Button size="sm" onClick={() => selectExtras(group, 'oldest')}>
                  {t('duplicates.keepOldest')}
                </Button>
              </div>

              {allSelected ? (
                <div className="flex items-center gap-2 px-4 py-2 bg-notrec/[0.08] border-b border-notrec/25 text-xs text-notrec">
                  <AlertTriangle className="w-3.5 h-3.5 shrink-0" />
                  {t('duplicates.allSelectedWarning')}
                </div>
              ) : null}

              <div className="divide-y divide-border/70">
                {group.copies.map((copy) => (
                  <div key={copy.item_id} className="group flex items-center gap-3 px-4 py-2.5 text-[13px]">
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
                    <span className="flex-1 text-xs text-muted truncate" title={copy.path}>
                      {truncateMiddle(copy.path, 80)}
                    </span>
                    <span className="text-xs text-muted whitespace-nowrap">
                      {formatRelativeTime(copy.modified, lang)}
                    </span>
                    <SizeText bytes={group.size_each} className="w-[70px] text-right" />
                    <button
                      type="button"
                      className="icon-btn opacity-60 group-hover:opacity-100"
                      onClick={() => void openInExplorer(summary.scan_id, copy.item_id)}
                      title={t('explorer.openInExplorer')}
                      aria-label={t('explorer.openInExplorer')}
                    >
                      <ExternalLink className="w-3.5 h-3.5" />
                    </button>
                  </div>
                ))}
              </div>
            </Card>
          );
        })
      )}
    </div>
  );
}
