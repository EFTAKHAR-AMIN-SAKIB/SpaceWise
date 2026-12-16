import { AlertTriangle, Cpu, Play, Power, RefreshCw } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { EmptyState } from '@/components/EmptyState';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { closeApp, getAiTools, isAutoClosableApp } from '@/lib/api';
import { useScanStore } from '@/stores/scanStore';
import { useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';
import { useUiStore } from '@/stores/uiStore';
import type { AiToolBucket, AiToolSummary } from '@/types/generated';

export function AiTools() {
  const { t } = useTranslation();
  const sandboxMode = useSettingsStore((s) => s.sandboxMode);
  const summary = useScanStore((s) => s.summary);
  const scanRevision = useScanStore((s) => s.scanRevision);
  const startScan = useScanStore((s) => s.startScan);
  const startSandboxScan = useScanStore((s) => s.startSandboxScan);
  const selectItems = useSelectionStore((s) => s.selectItems);
  const openOverride = useUiStore((s) => s.openOverride);
  const openActionConfirm = useUiStore((s) => s.openActionConfirm);

  const [tools, setTools] = useState<AiToolSummary[]>([]);
  const [loading, setLoading] = useState(false);

  const fetchTools = async (scanId: string) => {
    setLoading(true);
    try {
      const res = await getAiTools(scanId);
      setTools(res);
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

  if (!summary) {
    return (
      <EmptyState
        icon={<Cpu className="w-6 h-6" />}
        title={t('app.noScanTitle')}
        description={t('app.noScanDesc')}
        action={
          <div className="flex gap-2.5">
            <Button variant="primary" onClick={() => void startScan('quick')}>
              <Play className="w-4 h-4" />
              {t('app.runQuickScan')}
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

  const runningTools = tools.filter((tool) => tool.running);

  const handleSelectBucket = (tool: AiToolSummary, bucket: AiToolBucket) => {
    if (bucket.safety === 'locked') return;
    if (bucket.safety === 'not_recommended') {
      openOverride({
        title: `${tool.name} · ${bucket.label}`,
        impact: `Deleting ${bucket.label} will remove local data stored only on this PC.`,
        undo: 'Only from the Recycle Bin.',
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
        <div
          key={rt.id}
          className="flex items-center gap-2.5 px-4 py-3 rounded-[10px] bg-review/10 border border-review/35 text-[13px]"
        >
          <AlertTriangle className="w-4 h-4 text-review shrink-0" />
          <span className="flex-1">{t('aiTools.runningBanner', { app: rt.name })}</span>
          <div className="flex items-center gap-2 ml-auto">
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
          </div>
        </div>
      ))}

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        {tools.map((tool) => {
          const total = Math.max(1, tool.total);
          return (
            <Card key={tool.id}>
              <div className="flex items-center gap-3 mb-3">
                <div
                  className="w-[38px] h-[38px] rounded-[10px] grid place-items-center font-extrabold text-base shrink-0"
                  style={{
                    backgroundColor: `${tool.accent_color}26`,
                    color: tool.accent_color,
                  }}
                >
                  {tool.initial}
                </div>

                <div className="flex-1 min-w-0">
                  <div className="font-semibold text-sm">{tool.name}</div>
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

              <div className="flex h-2.5 rounded-full overflow-hidden bg-surface-2 mb-3">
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
                        width: `${Math.max(8, (b.size_on_disk / total) * 100)}%`,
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
                    className="flex items-center gap-2.5 py-2.5 cursor-pointer hover:bg-surface-2/40 rounded px-1 -mx-1 transition-colors"
                  >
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
                  Tip:{' '}
                  <code className="bg-bg border border-border px-1.5 py-0.5 rounded">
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
