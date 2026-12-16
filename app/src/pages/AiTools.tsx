import { AlertTriangle, RefreshCw } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { MOCK_AI_TOOLS } from '@/data/mockData';
import { useSelectionStore } from '@/stores/selectionStore';
import { useUiStore } from '@/stores/uiStore';
import type { AiToolBucket } from '@/types/models';

export function AiTools() {
  const { t } = useTranslation();
  const selectItems = useSelectionStore((s) => s.selectItems);
  const openOverride = useUiStore((s) => s.openOverride);
  const [checkedAt, setCheckedAt] = useState(0);

  const runningTool = MOCK_AI_TOOLS.find((tool) => tool.running);

  const handleSelectBucket = (toolName: string, bucket: AiToolBucket) => {
    if (bucket.safety === 'not_recommended') {
      openOverride({
        title: `${toolName} · ${bucket.label}`,
        impact: `Deleting ${bucket.label} will remove local data stored only on this PC.`,
        undo: 'Only from the Recycle Bin.',
        runningApp: runningTool?.name,
        items: [
          {
            id: bucket.itemId,
            path: bucket.path,
            name: `${toolName} · ${bucket.label}`,
            isDir: true,
            size: bucket.sizeOnDisk,
            sizeOnDisk: bucket.sizeOnDisk,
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
        id: bucket.itemId,
        name: `${toolName} · ${bucket.label}`,
        path: bucket.path,
        sizeOnDisk: bucket.sizeOnDisk,
        safety: bucket.safety,
      },
    ]);
  };

  return (
    <div className="space-y-4">
      {runningTool ? (
        <div className="flex items-center gap-2.5 px-4 py-3 rounded-[10px] bg-review/10 border border-review/35 text-[13px]">
          <AlertTriangle className="w-4 h-4 text-review shrink-0" />
          <span>{t('aiTools.runningBanner', { app: runningTool.name })}</span>
          <Button
            size="sm"
            className="ml-auto"
            onClick={() => setCheckedAt((n) => n + 1)}
            data-rechecked={checkedAt}
          >
            <RefreshCw className="w-3.5 h-3.5" />
            {t('aiTools.recheck')}
          </Button>
        </div>
      ) : null}

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        {MOCK_AI_TOOLS.map((tool) => {
          const total = Math.max(1, tool.total);
          return (
            <Card key={tool.id}>
              <div className="flex items-center gap-3 mb-3">
                <div
                  className="w-[38px] h-[38px] rounded-[10px] grid place-items-center font-extrabold text-base shrink-0"
                  style={{
                    backgroundColor: `${tool.accentColor}26`,
                    color: tool.accentColor,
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
                      : b.safety === 'review'
                        ? 'var(--review)'
                        : 'var(--notrec)';
                  return (
                    <div
                      key={b.itemId}
                      style={{
                        width: `${Math.max(8, (b.sizeOnDisk / total) * 100)}%`,
                        backgroundColor: color,
                      }}
                    />
                  );
                })}
              </div>

              <div className="divide-y divide-border">
                {tool.buckets.map((bucket) => (
                  <div
                    key={bucket.itemId}
                    onClick={() => handleSelectBucket(tool.name, bucket)}
                    className="flex items-center gap-2.5 py-2.5 cursor-pointer hover:bg-surface-2/40 rounded px-1 -mx-1 transition-colors"
                  >
                    <span className="flex-1 text-[13px] truncate">{bucket.label}</span>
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
                    <SizeText bytes={bucket.sizeOnDisk} className="min-w-[68px] text-right text-sm" />
                  </div>
                ))}
              </div>

              {tool.commandTip ? (
                <p className="text-xs text-muted mt-2.5">
                  Tip: <code className="bg-bg border border-border px-1.5 py-0.5 rounded">{tool.commandTip}</code>
                </p>
              ) : null}
            </Card>
          );
        })}
      </div>
    </div>
  );
}
