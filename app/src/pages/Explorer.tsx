import { useVirtualizer } from '@tanstack/react-virtual';
import { ChevronRight, Copy, ExternalLink, File, Folder, FolderOpen, Play } from 'lucide-react';
import { useEffect, useMemo, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { EmptyState } from '@/components/EmptyState';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Treemap } from '@/components/Treemap';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Checkbox } from '@/components/ui/Checkbox';
import { getTreeChildren, openInExplorer } from '@/lib/api';
import { useScanStore } from '@/stores/scanStore';
import { useSelectionStore } from '@/stores/selectionStore';
import { useUiStore } from '@/stores/uiStore';
import type { TreeNodeDto } from '@/types/generated';

type ExplorerSort = 'size_desc' | 'name_asc' | 'modified_desc';

export function Explorer() {
  const { t } = useTranslation();
  const summary = useScanStore((s) => s.summary);
  const scanRevision = useScanStore((s) => s.scanRevision);
  const startScan = useScanStore((s) => s.startScan);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const confirmedOverrides = useSelectionStore((s) => s.confirmedOverrides);
  const toggleItem = useSelectionStore((s) => s.toggleItem);
  const openOverride = useUiStore((s) => s.openOverride);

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

  if (!summary) {
    return (
      <EmptyState
        icon={<FolderOpen className="w-6 h-6" />}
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

  const drillInto = (node: TreeNodeDto) => {
    if (!node.is_dir || !node.has_children) return;
    setTrail((prev) => [...prev, { id: node.id, name: node.name }]);
  };

  const handleCopy = (path: string) => {
    void navigator.clipboard?.writeText(path);
    setCopiedPath(path);
    setTimeout(() => setCopiedPath(null), 1800);
  };

  const handleSelectNode = (node: TreeNodeDto) => {
    if (node.flags.locked || node.safety === 'locked') return;
    if (
      node.safety === 'not_recommended' &&
      !confirmedOverrides[node.id] &&
      !selectedItems[node.id]
    ) {
      openOverride({
        title: node.name,
        impact: 'Deleting this folder or file may break an app or remove important data.',
        undo: 'Only from the Recycle Bin.',
        cloudSynced: node.flags.cloud_synced,
        items: [
          {
            id: node.id,
            path: node.path,
            name: node.name,
            isDir: node.is_dir,
            size: node.size,
            sizeOnDisk: node.size_on_disk,
            fileCount: node.file_count,
            modified: node.modified,
            accessed: node.modified,
            safety: node.safety,
            category: node.category,
            flags: {
              cloudSynced: node.flags.cloud_synced,
              cloudPlaceholder: node.flags.cloud_placeholder,
              requiresAdmin: node.flags.requires_admin,
              appRunning: node.flags.app_running ?? undefined,
              inProject: node.flags.in_project ?? undefined,
              locked: node.flags.locked,
              reparsePoint: node.flags.reparse_point,
            },
          },
        ],
      });
      return;
    }

    toggleItem({
      id: node.id,
      name: node.name,
      path: node.path,
      sizeOnDisk: node.size_on_disk,
      safety: node.safety,
    });
  };

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-1.5 text-sm flex-wrap">
        {trail.map((crumb, index) => (
          <div key={`${crumb.id ?? 'root'}-${index}`} className="flex items-center gap-1.5">
            {index > 0 ? <ChevronRight className="w-4 h-4 text-muted" /> : null}
            <button
              type="button"
              onClick={() => setTrail(trail.slice(0, index + 1))}
              className="px-2.5 py-1 rounded-btn bg-surface border border-border hover:border-brand text-xs font-medium"
            >
              {crumb.name}
            </button>
          </div>
        ))}
      </div>

      <Card>
        <h2 className="text-sm font-semibold mb-3">{t('explorer.visualMap')}</h2>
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
            {loading ? <span className="text-xs text-muted">Loading…</span> : null}
            <select
              value={sort}
              onChange={(e) => setSort(e.target.value as ExplorerSort)}
              className="px-2.5 py-1 rounded-btn bg-bg border border-border text-xs font-normal text-text"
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
                  className="flex items-center gap-3 px-4 border-b border-border hover:bg-surface-2/40"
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
                      <Folder className="w-4 h-4 text-brand shrink-0" />
                    ) : (
                      <File className="w-4 h-4 text-muted shrink-0" />
                    )}
                    <div className="min-w-0">
                      <div className="font-semibold text-sm truncate">{node.name}</div>
                      <div className="text-xs text-muted truncate">
                        {isLocked ? t('smartClean.lockedTooltip') : node.path}
                      </div>
                    </div>
                  </button>

                  <SafetyBadge safety={node.safety} />
                  <SizeText bytes={node.size_on_disk} className="min-w-[78px] text-right text-sm" />

                  <Button
                    size="sm"
                    variant="ghost"
                    onClick={() => void openInExplorer(summary.scan_id, node.id)}
                    title={t('explorer.openInExplorer')}
                  >
                    <ExternalLink className="w-3.5 h-3.5" />
                  </Button>

                  <Button
                    size="sm"
                    variant="ghost"
                    onClick={() => handleCopy(node.path)}
                    title={t('explorer.copyPath')}
                  >
                    <Copy className="w-3.5 h-3.5" />
                    {copiedPath === node.path ? t('explorer.copied') : null}
                  </Button>
                </div>
              );
            })}
          </div>
        </div>
      </Card>
    </div>
  );
}
