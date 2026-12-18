import {
  Check,
  CheckCircle2,
  Copy,
  FolderOpen,
  Info,
  Loader2,
  Play,
  RotateCcw,
  Terminal,
  X,
} from 'lucide-react';
import { useEffect, useState, type ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { isAnyModalOpen } from '@/components/ui/Modal';
import { isTauriRuntime, openInExplorer, runOfficialCommand } from '@/lib/api';
import { useUiStore } from '@/stores/uiStore';

function Section({ icon, title, children }: { icon: ReactNode; title: string; children: ReactNode }) {
  return (
    <section className="py-4 border-b border-border last:border-b-0">
      <h4 className="text-[13px] font-semibold flex items-center gap-2 mb-1.5">
        {icon}
        {title}
      </h4>
      <div className="text-[13px] text-muted leading-relaxed">{children}</div>
    </section>
  );
}

export function InfoDrawer() {
  const { t } = useTranslation();
  const drawerContent = useUiStore((s) => s.drawerContent);
  const closeDrawer = useUiStore((s) => s.closeDrawer);
  const [copied, setCopied] = useState<'cmd' | 'path' | null>(null);
  const [cmdOutput, setCmdOutput] = useState<string | null>(null);
  const [runningCmd, setRunningCmd] = useState(false);

  // Fresh state every time a different item is opened.
  useEffect(() => {
    setCopied(null);
    setCmdOutput(null);
    setRunningCmd(false);
  }, [drawerContent]);

  useEffect(() => {
    if (!drawerContent) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && !isAnyModalOpen()) closeDrawer();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [drawerContent, closeDrawer]);

  if (!drawerContent) return null;

  const isWarningLevel =
    drawerContent.safety === 'not_recommended' || drawerContent.safety === 'review';
  const canOpen = drawerContent.scanId !== undefined && drawerContent.itemId !== undefined;

  const copy = (text: string, kind: 'cmd' | 'path') => {
    void navigator.clipboard?.writeText(text);
    setCopied(kind);
    setTimeout(() => setCopied(null), 1600);
  };

  const runCommand = () => {
    if (!drawerContent.command) return;
    setRunningCmd(true);
    setCmdOutput(null);
    void runOfficialCommand(drawerContent.command)
      .then((res) => {
        setCmdOutput(
          res.stdout || res.stderr || (res.success ? t('drawer.cmdDone') : t('drawer.cmdFailed'))
        );
      })
      .catch((err) => setCmdOutput(err instanceof Error ? err.message : String(err)))
      .finally(() => setRunningCmd(false));
  };

  return (
    <div className="fixed inset-0 z-30 flex justify-end bg-overlay/40 animate-fade" onClick={closeDrawer}>
      <aside
        role="dialog"
        aria-modal="true"
        aria-labelledby="drawer-title"
        className="w-[420px] max-w-full h-full bg-surface border-l border-border px-6 py-5 overflow-y-auto shadow-float animate-slide-in"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-start justify-between gap-3 pb-4 border-b border-border">
          <div className="min-w-0">
            <SafetyBadge safety={drawerContent.safety} size="md" />
            <h2 id="drawer-title" className="font-display text-[19px] font-semibold mt-2.5 break-words leading-snug">
              {drawerContent.title}
            </h2>
            <div className="text-xs text-muted mt-1">
              <SizeText bytes={drawerContent.sizeOnDisk} /> {t('drawer.onDisk')}
            </div>
          </div>
          <button
            type="button"
            onClick={closeDrawer}
            aria-label={t('reviewModal.close')}
            className="icon-btn"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <Section
          icon={<CheckCircle2 className={isWarningLevel ? 'w-4 h-4 text-review' : 'w-4 h-4 text-safe'} />}
          title={isWarningLevel ? t('drawer.whatIsThis') : t('drawer.whySafe')}
        >
          {drawerContent.why}
        </Section>

        <Section icon={<Info className="w-4 h-4 text-rebuildable" />} title={t('drawer.whatHappens')}>
          {drawerContent.impact}
        </Section>

        <Section icon={<RotateCcw className="w-4 h-4 text-brand" />} title={t('drawer.howToUndo')}>
          {drawerContent.undo}
        </Section>

        {drawerContent.command ? (
          <Section icon={<Terminal className="w-4 h-4 text-muted" />} title={t('drawer.officialCommand')}>
            <p className="text-xs mb-2">{t('drawer.officialCommandHint')}</p>
            <div className="flex items-stretch gap-1.5">
              <code className="flex-1 block bg-bg border border-border px-2.5 py-2 rounded-[8px] font-mono text-xs text-text break-all">
                {drawerContent.command}
              </code>
              <button
                type="button"
                onClick={() => copy(drawerContent.command ?? '', 'cmd')}
                className="icon-btn h-auto w-9 border-border"
                aria-label={t('drawer.copy')}
                title={t('drawer.copy')}
              >
                {copied === 'cmd' ? <Check className="w-3.5 h-3.5 text-safe" /> : <Copy className="w-3.5 h-3.5" />}
              </button>
            </div>
            {isTauriRuntime() ? (
              <div className="mt-2.5">
                <Button size="sm" disabled={runningCmd} onClick={runCommand}>
                  {runningCmd ? <Loader2 className="w-3 h-3 animate-spin" /> : <Play className="w-3 h-3" />}
                  {runningCmd ? t('drawer.cmdRunning') : t('drawer.cmdRun')}
                </Button>
                {cmdOutput ? (
                  <pre className="mt-2 p-2.5 rounded-[8px] bg-bg border border-border font-mono text-[11px] text-muted whitespace-pre-wrap max-h-32 overflow-y-auto">
                    {cmdOutput}
                  </pre>
                ) : null}
              </div>
            ) : null}
          </Section>
        ) : null}

        {drawerContent.path ? (
          <Section icon={<FolderOpen className="w-4 h-4 text-muted" />} title={t('drawer.location')}>
            <code className="block bg-bg border border-border px-2.5 py-2 rounded-[8px] font-mono text-xs text-text break-all">
              {drawerContent.path}
            </code>
            <div className="flex flex-wrap gap-2 mt-2.5">
              {canOpen ? (
                <Button
                  size="sm"
                  onClick={() => void openInExplorer(drawerContent.scanId ?? '', drawerContent.itemId ?? 0)}
                >
                  <FolderOpen className="w-3.5 h-3.5" />
                  {t('drawer.openExplorer')}
                </Button>
              ) : null}
              <Button size="sm" variant="ghost" onClick={() => copy(drawerContent.path, 'path')}>
                {copied === 'path' ? <Check className="w-3.5 h-3.5 text-safe" /> : <Copy className="w-3.5 h-3.5" />}
                {copied === 'path' ? t('explorer.copied') : t('explorer.copyPath')}
              </Button>
            </div>
          </Section>
        ) : null}
      </aside>
    </div>
  );
}
