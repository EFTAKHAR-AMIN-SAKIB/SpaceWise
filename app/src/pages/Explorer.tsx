import { useVirtualizer } from '@tanstack/react-virtual';
import { Check, ChevronRight, Copy, ExternalLink, File, Folder, FolderOpen, Loader2 } from 'lucide-react';
import { useEffect, useMemo, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { NoScanState } from '@/components/NoScanState';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Treemap } from '@/components/Treemap';
import { Card } from '@/components/ui/Card';
import { Checkbox } from '@/components/ui/Checkbox';
import { getTreeChildren, openInExplorer } from '@/lib/api';
import { useScanStore } from '@/stores/scanStore';
import { useItemSelect } from '@/hooks/useItemSelect';
import { cn } from '@/lib/utils';
import type { TreeNodeDto } from '@/types/generated';

type ExplorerSort = 'size_desc' | 'name_asc' | 'modified_desc';

export function Explorer() {
  const { t } = useTranslation();
  const summary = useScanStore((s) => s.summary);
  const scanRevision = useScanStore((s) => s.scanRevision);
  const { toggle, selectedItems } = useItemSelect();

  const [trail, setTrail] = useState<{ id: number | null; name: string }[]>([
    { id: null, name: t('explorer.breadcrumbRoot') },
  ]);
  const [children, setChildren] = useState<TreeNodeDto[]>([]);
  const [sort, setSort] = useState<ExplorerSort>('size_desc');
  const [loading, setLoading] = useState(false);
  const [copiedPath, setCopiedPath] = useState<string | null>(null);
  const scrollRef = useRef<HTMLDivElement>(null);

  const currentNodeId = trail[trail.length - 1]?.id ?? null;

  useEffect(() => {
    setTrail([{ id: null, name: t('explorer.breadcrumbRoot') }]);
  }, [summary?.scan_id, t]);

  useEffect(() => {
    if (!summary) return;
    let cancelled = false;
    setLoading(true);
    void getTreeChildren(summary.scan_id, currentNodeId)
      .then((nodes) => {
        if (!cancelled) {
          setChildren(nodes);
          setLoading(false);
        }
      })
      .catch(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [summary, scanRevision, currentNodeId]);

  const sortedChildren = useMemo(() => {
    const copy = [...children];
    if (sort === 'name_asc') {
      copy.sort((a, b) => a.name.toLowerCase().localeCompare(b.name.toLowerCase()));
    } else if (sort === 'modified_desc') {
      copy.sort((a, b) => b.modified - a.modified);
    } else {
      copy.sort((a, b) => b.size_on_disk - a.size_on_disk);
    }
    return copy;
  }, [children, sort]);

  const rowVirtualizer = useVirtualizer({
    count: sortedChildren.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => 56,
    overscan: 8,
  });

  if (!summary) return <NoScanState icon={<FolderOpen className="w-6 h-6" />} />;

  const drillInto = (node: TreeNodeDto) => {
    if (!node.is_dir || !node.has_children) return;
    setTrail((prev) => [...prev, { id: node.id, name: node.name }]);
  };

  const handleCopy = (path: string) => {
    void navigator.clipboard?.writeText(path);
    setCopiedPath(path);
    setTimeout(() => setCopiedPath(null), 1800);
  };

  const handleSelectNode = (node: TreeNodeDto) =>
    toggle(node, { impact: t('explorer.overrideImpact'), undo: t('override.genericUndo') });

  return (
    <div className="space-y-4">
      <nav aria-label="Breadcrumb" className="flex items-center gap-1 text-sm flex-wrap">
        {trail.map((crumb, index) => {
          const last = index === trail.length - 1;
          return (
            <div key={`${crumb.id ?? 'root'}-${index}`} className="flex items-center gap-1">
              {index > 0 ? <ChevronRight className="w-3.5 h-3.5 text-faint" /> : null}
              <button
                type="button"
                disabled={last}
                onClick={() => setTrail(trail.slice(0, index + 1))}
                className={cn(
                  'px-2 h-7 rounded-[7px] text-[13px] transition-colors',
                  last ? 'font-semibold text-text cursor-default' : 'text-muted hover:text-text hover:bg-surface-2'
                )}
              >
                {crumb.name}
              </button>
            </div>
          );
        })}
      </nav>

      <Card>
        <div className="flex items-baseline justify-between gap-3 mb-3">
          <h2 className="font-display text-[15px] font-semibold">{t('explorer.visualMap')}</h2>
          <span className="text-xs text-muted">{t('explorer.mapHint')}</span>
        </div>
        <Treemap
          nodes={sortedChildren}
          onDrill={drillInto}
          onContextAction={(action, node) => {
            if (action === 'explorer') void openInExplorer(summary.scan_id, node.id);
            else if (action === 'copy') handleCopy(node.path);
            else if (action === 'cart') handleSelectNode(node);
          }}
        />
      </Card>

      <Card className="p-0 overflow-hidden">
        <div className="px-4 py-3 border-b border-border text-sm font-semibold flex items-center justify-between gap-3">
          <span>
            {t('explorer.folderContents')} ({sortedChildren.length})
          </span>
          <div className="flex items-center gap-2">
            {loading ? <Loader2 className="w-3.5 h-3.5 text-muted animate-spin" /> : null}
            <select
              value={sort}
              onChange={(e) => setSort(e.target.value as ExplorerSort)}
              className="field text-xs h-8 font-normal"
            >
              <option value="size_desc">{t('categoriesPage.sortSizeDesc')}</option>
              <option value="name_asc">{t('categoriesPage.sortNameAsc')}</option>
              <option value="modified_desc">{t('categoriesPage.sortDateDesc')}</option>
            </select>
          </div>
        </div>

        <div ref={scrollRef} className="max-h-[460px] overflow-y-auto">
          <div
            style={{
              height: `${rowVirtualizer.getTotalSize()}px`,
              position: 'relative',
            }}
          >
            {rowVirtualizer.getVirtualItems().map((vRow) => {
              const node = sortedChildren[vRow.index];
              if (!node) return null;
              const isLocked = Boolean(node.flags.locked || node.safety === 'locked');
              return (
                <div
                  key={node.id}
                  style={{
                    position: 'absolute',
                    top: 0,
                    left: 0,
                    width: '100%',
                    height: `${vRow.size}px`,
                    transform: `translateY(${vRow.start}px)`,
                  }}
                  className="group flex items-center gap-3 px-4 border-b border-border/70 hover:bg-surface-2/50"
                >
                  <Checkbox
                    checked={Boolean(selectedItems[node.id])}
                    locked={isLocked}
                    danger={node.safety === 'not_recommended'}
                    title={isLocked ? t('smartClean.lockedTooltip') : undefined}
                    ariaLabel={node.name}
                    onToggle={() => handleSelectNode(node)}
                  />

                  <button
                    type="button"
                    onClick={() => drillInto(node)}
                    className="flex items-center gap-2.5 flex-1 min-w-0 text-left"
                  >
                    {node.is_dir ? (
                      <Folder className="w-4 h-4 text-review shrink-0" fill="currentColor" fillOpacity={0.18} />
                    ) : (
                      <File className="w-4 h-4 text-muted shrink-0" />
                    )}
                    <div className="min-w-0">
                      <div className="font-medium text-[13.5px] truncate">{node.name}</div>
                      <div className="text-xs text-faint truncate">
                        {isLocked ? t('smartClean.lockedTooltip') : node.path}
                      </div>
                    </div>
                  </button>

                  <SafetyBadge safety={node.safety} />
                  <SizeText bytes={node.size_on_disk} className="min-w-[78px] text-right text-sm" />

                  <div className="flex items-center gap-0.5 opacity-60 group-hover:opacity-100 transition-opacity">
                    <button
                      type="button"
                      className="icon-btn"
                      onClick={() => void openInExplorer(summary.scan_id, node.id)}
                      title={t('explorer.openInExplorer')}
                      aria-label={t('explorer.openInExplorer')}
                    >
                      <ExternalLink className="w-3.5 h-3.5" />
                    </button>
                    <button
                      type="button"
                      className="icon-btn"
                      onClick={() => handleCopy(node.path)}
                      title={t('explorer.copyPath')}
                      aria-label={t('explorer.copyPath')}
                    >
                      {copiedPath === node.path ? <Check className="w-3.5 h-3.5 text-safe" /> : <Copy className="w-3.5 h-3.5" />}
                    </button>
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      </Card>
    </div>
  );
}
