import { Cpu, Power, RefreshCw } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { EmptyState } from '@/components/EmptyState';
import { NoScanState } from '@/components/NoScanState';
import { Notice } from '@/components/Notice';
import { Checkbox } from '@/components/ui/Checkbox';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { closeApp, getAiTools, isAutoClosableApp } from '@/lib/api';
import { useScanStore } from '@/stores/scanStore';
import { useSelectionStore } from '@/stores/selectionStore';
import { useUiStore } from '@/stores/uiStore';
import type { AiToolBucket, AiToolSummary } from '@/types/generated';

export function AiTools() {
  const { t } = useTranslation();
  const summary = useScanStore((s) => s.summary);
  const scanRevision = useScanStore((s) => s.scanRevision);
  const selectItems = useSelectionStore((s) => s.selectItems);
  const deselectItems = useSelectionStore((s) => s.deselectItems);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const openOverride = useUiStore((s) => s.openOverride);
  const openActionConfirm = useUiStore((s) => s.openActionConfirm);

  const [tools, setTools] = useState<AiToolSummary[]>([]);
  const [loading, setLoading] = useState(false);

  const fetchTools = async (scanId: string) => {
    setLoading(true);
    try {
      const res = await getAiTools(scanId);
      setTools(res);
    } catch {
      setTools([]);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    if (!summary) {
      setTools([]);
      return;
    }
    void fetchTools(summary.scan_id);
  }, [summary, scanRevision]);

  if (!summary) return <NoScanState icon={<Cpu className="w-6 h-6" />} />;

  const runningTools = tools.filter((tool) => tool.running);

  const handleSelectBucket = (tool: AiToolSummary, bucket: AiToolBucket) => {
    if (bucket.safety === 'locked') return;
    if (selectedItems[bucket.item_id]) {
      deselectItems([bucket.item_id]);
      return;
    }
    if (bucket.safety === 'not_recommended') {
      openOverride({
        title: `${tool.name} · ${bucket.label}`,
        impact: t('aiTools.overrideImpact', { label: bucket.label }),
        undo: t('override.genericUndo'),
        runningApp: tool.running ? tool.name : undefined,
        items: [
          {
            id: bucket.item_id,
            path: bucket.path,
            name: `${tool.name} · ${bucket.label}`,
            isDir: true,
            size: bucket.size_on_disk,
            sizeOnDisk: bucket.size_on_disk,
            fileCount: 1,
            modified: Date.now(),
            accessed: Date.now(),
            safety: 'not_recommended',
            category: 'AiTools',
            flags: {
              cloudSynced: false,
              cloudPlaceholder: false,
              requiresAdmin: false,
              locked: false,
              reparsePoint: false,
            },
          },
        ],
      });
      return;
    }

    selectItems([
      {
        id: bucket.item_id,
        name: `${tool.name} · ${bucket.label}`,
        path: bucket.path,
        sizeOnDisk: bucket.size_on_disk,
        safety: bucket.safety,
      },
    ]);
  };

  if (!loading && tools.length === 0) {
    return (
      <EmptyState
        icon={<Cpu className="w-6 h-6" />}
        title={t('aiTools.emptyTitle')}
        description={t('aiTools.emptyDesc')}
      />
    );
  }

  return (
    <div className="space-y-4">
      {runningTools.map((rt) => (
        <Notice
          key={rt.id}
          tone="warn"
          action={
            <>
            {isAutoClosableApp(rt.name) ? (
              <Button
                size="sm"
                variant="secondary"
                onClick={() =>
                  openActionConfirm({
                    title: t('reviewModal.closeAppConfirmTitle', { app: rt.name }),
                    description: t('reviewModal.closeAppConfirmDesc', { app: rt.name }),
                    detail: t('reviewModal.closeAppConfirmDetail', { app: rt.name }),
                    confirmLabel: t('reviewModal.closeAppBtn', { app: rt.name }),
                    onConfirm: async () => {
                      await closeApp(rt.name);
                      await fetchTools(summary.scan_id);
                    },
                  })
                }
              >
                <Power className="w-3.5 h-3.5" />
                {t('reviewModal.closeAppBtn', { app: rt.name })}
              </Button>
            ) : null}
            <Button
              size="sm"
              disabled={loading}
              onClick={() => void fetchTools(summary.scan_id)}
            >
              <RefreshCw className="w-3.5 h-3.5" />
              {t('aiTools.recheck')}
            </Button>
            </>
          }
        >
          {t('aiTools.runningBanner', { app: rt.name })}
        </Notice>
      ))}

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        {tools.map((tool) => {
          const total = Math.max(1, tool.total);
          return (
            <Card key={tool.id}>
              <div className="flex items-center gap-3 mb-3">
                <div
                  className="w-[38px] h-[38px] rounded-[11px] grid place-items-center font-display font-bold text-base shrink-0"
                  style={{
                    backgroundColor: `${tool.accent_color}26`,
                    color: tool.accent_color,
                  }}
                >
                  {tool.initial}
                </div>

                <div className="flex-1 min-w-0">
                  <div className="font-display font-semibold text-[15px]">{tool.name}</div>
                  <div className="text-xs text-muted flex items-center gap-1.5">
                    {tool.subtitle ? (
                      <span>{tool.subtitle}</span>
                    ) : (
                      <>
                        <span
                          className="w-2 h-2 rounded-full inline-block"
                          style={{
                            backgroundColor: tool.running ? 'var(--safe)' : 'var(--muted)',
                          }}
                        />
                        <span>
                          {tool.running ? t('aiTools.running') : t('aiTools.notRunning')}
                        </span>
                      </>
                    )}
                  </div>
                </div>

                <SizeText bytes={tool.total} className="text-base" />
              </div>

              <div className="flex gap-[2px] h-2 rounded-full overflow-hidden bg-surface-2 mb-3">
                {tool.buckets.map((b) => {
                  const color =
                    b.safety === 'safe'
                      ? 'var(--safe)'
                      : b.safety === 'rebuildable'
                        ? 'var(--rebuildable)'
                        : b.safety === 'review'
                          ? 'var(--review)'
                          : 'var(--notrec)';
                  return (
                    <div
                      key={b.item_id}
                      style={{
                        flexGrow: Math.max(0.03, b.size_on_disk / total),
                        flexBasis: 0,
                        backgroundColor: color,
                      }}
                    />
                  );
                })}
              </div>

              <div className="divide-y divide-border">
                {tool.buckets.map((bucket) => (
                  <div
                    key={bucket.item_id}
                    onClick={() => handleSelectBucket(tool, bucket)}
                    className="flex items-center gap-2.5 py-2.5 cursor-pointer hover:bg-surface-2/50 rounded-[8px] px-1.5 -mx-1.5 transition-colors"
                  >
                    <Checkbox
                      checked={Boolean(selectedItems[bucket.item_id])}
                      locked={bucket.safety === 'locked'}
                      danger={bucket.safety === 'not_recommended'}
                      ariaLabel={bucket.label}
                      onToggle={() => handleSelectBucket(tool, bucket)}
                    />
                    <span className="flex-1 text-[13px] truncate" title={bucket.path}>
                      {bucket.label}
                    </span>
                    <SafetyBadge
                      safety={bucket.safety}
                      labelOverride={
                        bucket.safety === 'safe'
                          ? t('aiTools.safeToClean')
                          : bucket.note
                            ? `${t(`safety.${bucket.safety}`)} · ${bucket.note}`
                            : undefined
                      }
                    />
                    <SizeText bytes={bucket.size_on_disk} className="min-w-[68px] text-right text-sm" />
                  </div>
                ))}
              </div>

              {tool.command_tip ? (
                <p className="text-xs text-muted mt-2.5">
                  {t('aiTools.tip')}{' '}
                  <code className="font-mono bg-bg border border-border px-1.5 py-0.5 rounded-[6px]">
                    {tool.command_tip}
                  </code>
                </p>
              ) : null}
            </Card>
          );
        })}
      </div>
    </div>
  );
}
