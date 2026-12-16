import { CheckCircle2, FolderOpen, Info, RotateCcw, Terminal, X } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { useUiStore } from '@/stores/uiStore';

export function InfoDrawer() {
  const { t } = useTranslation();
  const drawerContent = useUiStore((s) => s.drawerContent);
  const closeDrawer = useUiStore((s) => s.closeDrawer);
  const [notice, setNotice] = useState(false);

  if (!drawerContent) return null;

  const isWarningLevel = drawerContent.safety === 'not_recommended';

  return (
    <div className="fixed inset-0 z-30 flex justify-end bg-black/40" onClick={closeDrawer}>
      <aside
        className="w-[400px] max-w-full h-full bg-surface border-l border-border p-6 overflow-y-auto shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-start justify-between gap-3">
          <div>
            <SafetyBadge safety={drawerContent.safety} />
            <h2 className="text-lg font-semibold mt-2.5">{drawerContent.title}</h2>
            <div className="text-xs text-muted mt-1">
              <SizeText bytes={drawerContent.sizeOnDisk} />
            </div>
          </div>
          <button
            type="button"
            onClick={closeDrawer}
            aria-label="Close drawer"
            className="w-7 h-7 rounded-[7px] border border-border text-muted hover:text-text grid place-items-center shrink-0"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="mt-5 p-3.5 rounded-[10px] bg-surface-2">
          <h4 className="text-[13px] font-semibold flex items-center gap-2 mb-1.5">
            <CheckCircle2 className="w-4 h-4 text-safe" />
            {isWarningLevel ? t('drawer.whatIsThis') : t('drawer.whySafe')}
          </h4>
          <p className="text-[13px] text-muted leading-relaxed">{drawerContent.why}</p>
        </div>

        <div className="mt-3 p-3.5 rounded-[10px] bg-surface-2">
          <h4 className="text-[13px] font-semibold flex items-center gap-2 mb-1.5">
            <Info className="w-4 h-4 text-rebuildable" />
            {t('drawer.whatHappens')}
          </h4>
          <p className="text-[13px] text-muted leading-relaxed">{drawerContent.impact}</p>
        </div>

        <div className="mt-3 p-3.5 rounded-[10px] bg-surface-2">
          <h4 className="text-[13px] font-semibold flex items-center gap-2 mb-1.5">
            <RotateCcw className="w-4 h-4 text-brand" />
            {t('drawer.howToUndo')}
          </h4>
          <p className="text-[13px] text-muted leading-relaxed">{drawerContent.undo}</p>
        </div>

        {drawerContent.command ? (
          <div className="mt-3 p-3.5 rounded-[10px] bg-surface-2">
            <h4 className="text-[13px] font-semibold flex items-center gap-2 mb-1.5">
              <Terminal className="w-4 h-4 text-muted" />
              {t('drawer.officialCommand')}
            </h4>
            <code className="block bg-bg border border-border px-2.5 py-1.5 rounded-md text-xs break-all">
              {drawerContent.command}
            </code>
          </div>
        ) : null}

        {drawerContent.path ? (
          <div className="mt-3 p-3.5 rounded-[10px] bg-surface-2">
            <h4 className="text-[13px] font-semibold flex items-center gap-2 mb-1.5">
              <FolderOpen className="w-4 h-4 text-muted" />
              {t('drawer.location')}
            </h4>
            <code className="block bg-bg border border-border px-2.5 py-1.5 rounded-md text-xs break-all">
              {drawerContent.path}
            </code>
            <Button
              size="sm"
              className="mt-2.5"
              onClick={() => {
                setNotice(true);
                setTimeout(() => setNotice(false), 2500);
              }}
            >
              <FolderOpen className="w-3.5 h-3.5" />
              {t('drawer.openExplorer')}
            </Button>
            {notice ? (
              <div className="text-[11.5px] text-brand mt-2">{t('drawer.explorerPreviewToast')}</div>
            ) : null}
          </div>
        ) : null}
      </aside>
    </div>
  );
}
