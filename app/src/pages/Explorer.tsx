import { ChevronRight, Copy, Folder, FolderOpen } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Checkbox } from '@/components/ui/Checkbox';
import { MOCK_EXPLORER_ROOT } from '@/data/mockData';
import { formatBytes, formatCount } from '@/lib/format';
import { useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';
import type { ExplorerNode } from '@/types/models';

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
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const toggleItem = useSelectionStore((s) => s.toggleItem);

  const [trail, setTrail] = useState<ExplorerNode[]>([MOCK_EXPLORER_ROOT]);
  const [copiedPath, setCopiedPath] = useState<string | null>(null);

  const current = trail[trail.length - 1] ?? MOCK_EXPLORER_ROOT;
  const children = current.children ?? [];
  const totalChildrenBytes = Math.max(
    1,
    children.reduce((sum, node) => sum + node.sizeOnDisk, 0)
  );

  const drillInto = (node: ExplorerNode) => {
    if (!node.children || node.children.length === 0) return;
    setTrail((prev) => [...prev, node]);
  };

  const handleCopy = (path: string) => {
    void navigator.clipboard?.writeText(path);
    setCopiedPath(path);
    setTimeout(() => setCopiedPath(null), 1800);
  };

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-1.5 text-sm flex-wrap">
        {trail.map((node, index) => (
          <div key={node.id} className="flex items-center gap-1.5">
            {index > 0 ? <ChevronRight className="w-4 h-4 text-muted" /> : null}
            <button
              type="button"
              onClick={() => setTrail(trail.slice(0, index + 1))}
              className="px-2.5 py-1 rounded-btn bg-surface border border-border hover:border-brand text-xs font-medium"
            >
              {node.name}
            </button>
          </div>
        ))}
      </div>

      <Card>
        <h2 className="text-sm font-semibold mb-3">{t('explorer.visualMap')}</h2>
        <div className="flex flex-wrap gap-2 min-h-[140px]">
          {children.map((node) => {
            const pct = Math.max(14, Math.round((node.sizeOnDisk / totalChildrenBytes) * 100));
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
                    {formatBytes(node.sizeOnDisk)}
                  </div>
                  <div className="text-[11px] text-muted">
                    {formatCount(node.fileCount, lang)} files
                  </div>
                </div>
              </button>
            );
          })}
        </div>
      </Card>

      <Card className="p-0 overflow-hidden">
        <div className="px-4 py-3 border-b border-border text-sm font-semibold">
          {t('explorer.folderContents')}
        </div>
        <div className="divide-y divide-border">
          {children.map((node) => {
            const isLocked = Boolean(node.locked || node.safety === 'locked');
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
                      sizeOnDisk: node.sizeOnDisk,
                      safety: node.safety,
                    })
                  }
                />

                <button
                  type="button"
                  onClick={() => drillInto(node)}
                  className="flex items-center gap-2.5 flex-1 min-w-0 text-left"
                >
                  {node.children ? (
                    <FolderOpen className="w-4 h-4 text-brand shrink-0" />
                  ) : (
                    <Folder className="w-4 h-4 text-muted shrink-0" />
                  )}
                  <div className="min-w-0">
                    <div className="font-semibold text-sm truncate">{node.name}</div>
                    <div className="text-xs text-muted truncate">
                      {isLocked ? t('smartClean.lockedTooltip') : node.path}
                    </div>
                  </div>
                </button>

                <SafetyBadge safety={node.safety} />
                <SizeText bytes={node.sizeOnDisk} className="min-w-[78px] text-right text-sm" />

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
