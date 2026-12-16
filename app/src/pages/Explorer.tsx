import { ChevronRight, Copy, ExternalLink, File, Folder, FolderOpen, Play } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { EmptyState } from '@/components/EmptyState';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Checkbox } from '@/components/ui/Checkbox';
import { getTreeChildren, openInExplorer } from '@/lib/api';
import { formatBytes, formatCount } from '@/lib/format';
import { useScanStore } from '@/stores/scanStore';
import { useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';
import type { TreeNodeDto } from '@/types/generated';

const BLOCK_COLOR: Record<string, string> = {
  safe: 'rgba(34, 197, 94, 0.22)',
  rebuildable: 'rgba(59, 130, 246, 0.22)',
  review: 'rgba(245, 158, 11, 0.20)',
  not_recommended: 'rgba(239, 68, 68, 0.20)',
  locked: 'rgba(100, 116, 139, 0.22)',
};

export function Explorer() {
  const { t } = useTranslation();
  const lang = useSettingsStore((s) => s.language);
  const summary = useScanStore((s) => s.summary);
  const startScan = useScanStore((s) => s.startScan);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const toggleItem = useSelectionStore((s) => s.toggleItem);

  const [trail, setTrail] = useState<{ id: number | null; name: string }[]>([
    { id: null, name: t('explorer.breadcrumbRoot') },
  ]);
  const [children, setChildren] = useState<TreeNodeDto[]>([]);
  const [loading, setLoading] = useState(false);
  const [copiedPath, setCopiedPath] = useState<string | null>(null);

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
  }, [summary, currentNodeId]);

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

  const totalChildrenBytes = Math.max(
    1,
    children.slice(0, 12).reduce((sum, node) => sum + node.size_on_disk, 0)
  );

  const drillInto = (node: TreeNodeDto) => {
    if (!node.is_dir || !node.has_children) return;
    setTrail((prev) => [...prev, { id: node.id, name: node.name }]);
  };

  const handleCopy = (path: string) => {
    void navigator.clipboard?.writeText(path);
    setCopiedPath(path);
    setTimeout(() => setCopiedPath(null), 1800);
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
        <div className="flex flex-wrap gap-2 min-h-[120px]">
          {children.slice(0, 10).map((node) => {
            const pct = Math.max(14, Math.round((node.size_on_disk / totalChildrenBytes) * 100));
            return (
              <button
                key={node.id}
                type="button"
                onClick={() => drillInto(node)}
                style={{
                  flexBasis: `${pct}%`,
                  flexGrow: 1,
                  backgroundColor: BLOCK_COLOR[node.safety] ?? BLOCK_COLOR.review,
                }}
                className="min-w-[140px] p-3 rounded-[10px] border border-border text-left flex flex-col justify-between hover:border-brand transition-colors"
              >
                <div className="font-semibold text-sm truncate">{node.name}</div>
                <div className="mt-4">
                  <div className="text-base font-bold tabular-nums">
                    {formatBytes(node.size_on_disk)}
                  </div>
                  <div className="text-[11px] text-muted">
                    {formatCount(node.file_count, lang)} files
                  </div>
                </div>
              </button>
            );
          })}
        </div>
      </Card>

      <Card className="p-0 overflow-hidden">
        <div className="px-4 py-3 border-b border-border text-sm font-semibold flex justify-between">
          <span>{t('explorer.folderContents')}</span>
          {loading ? <span className="text-xs text-muted">Loading…</span> : null}
        </div>
        <div className="divide-y divide-border">
          {children.slice(0, 150).map((node) => {
            const isLocked = Boolean(node.flags.locked || node.safety === 'locked');
            return (
              <div
                key={node.id}
                className="flex items-center gap-3 px-4 py-3 hover:bg-surface-2/40"
              >
                <Checkbox
                  checked={Boolean(selectedItems[node.id])}
                  locked={isLocked}
                  title={isLocked ? t('smartClean.lockedTooltip') : undefined}
                  ariaLabel={node.name}
                  onToggle={() =>
                    toggleItem({
                      id: node.id,
                      name: node.name,
                      path: node.path,
                      sizeOnDisk: node.size_on_disk,
                      safety: node.safety,
                    })
                  }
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
                    <div className="text-xs text-muted truncate">{node.path}</div>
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
      </Card>
    </div>
  );
}
