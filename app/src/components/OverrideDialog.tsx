import { AlertTriangle, Loader2 } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { SafetyBadge } from '@/components/SafetyBadge';
import { Button } from '@/components/ui/Button';
import { backupItems, isTauriRuntime } from '@/lib/api';
import { useScanStore } from '@/stores/scanStore';
import { useSelectionStore } from '@/stores/selectionStore';
import { useUiStore } from '@/stores/uiStore';

const FIVE_GB = 5 * 1024 * 1024 * 1024;

export function OverrideDialog() {
  const { t } = useTranslation();
  const overrideTarget = useUiStore((s) => s.overrideTarget);
  const closeOverride = useUiStore((s) => s.closeOverride);
  const confirmOverrideAndSelect = useSelectionStore((s) => s.confirmOverrideAndSelect);
  const summary = useScanStore((s) => s.summary);

  const [makeBackup, setMakeBackup] = useState(true);
  const [understood, setUnderstood] = useState(false);
  const [typed, setTyped] = useState('');
  const [backingUp, setBackingUp] = useState(false);
  const [backupErr, setBackupErr] = useState<string | null>(null);

  useEffect(() => {
    if (!overrideTarget) return;
    const totalSize = overrideTarget.items.reduce((sum, item) => sum + item.sizeOnDisk, 0);
    setMakeBackup(totalSize < FIVE_GB);
    setUnderstood(false);
    setTyped('');
    setBackingUp(false);
    setBackupErr(null);
  }, [overrideTarget]);

  if (!overrideTarget) return null;

  const canConfirm = understood && typed.trim() === 'DELETE' && !backingUp;

  const handleConfirm = async () => {
    if (!canConfirm) return;
    setBackupErr(null);

    if (makeBackup && summary && isTauriRuntime()) {
      setBackingUp(true);
      try {
        await backupItems(
          summary.scan_id,
          overrideTarget.items.map((i) => i.id),
          null
        );
      } catch (err) {
        setBackingUp(false);
        setBackupErr(err instanceof Error ? err.message : String(err));
        return;
      }
      setBackingUp(false);
    }

    confirmOverrideAndSelect(
      overrideTarget.items.map((item) => ({
        id: item.id,
        name: item.name,
        path: item.path,
        sizeOnDisk: item.sizeOnDisk,
        safety: item.safety,
      }))
    );
    closeOverride();
  };

  return (
    <div className="fixed inset-0 z-40 grid place-items-center bg-black/65 p-4" onClick={closeOverride}>
      <div
        className="w-[480px] max-w-full bg-surface border border-[#3a2530] rounded-[14px] p-6 shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <SafetyBadge safety="not_recommended" />

        <h2 className="text-lg font-semibold mt-3 mb-2.5">
          {t('override.title', { name: overrideTarget.title })}
        </h2>

        <div className="p-3.5 rounded-[10px] bg-notrec/10 border border-notrec/30 text-[13px] space-y-2">
          <p>
            <b className="text-text">{t('override.whatWillHappen')}</b>{' '}
            <span className="text-muted">{overrideTarget.impact}</span>
          </p>
          <p>
            <b className="text-text">{t('override.undo')}</b>{' '}
            <span className="text-muted">{overrideTarget.undo}</span>
          </p>
        </div>

        {overrideTarget.runningApp ? (
          <p className="text-xs text-review mt-3 flex items-center gap-1.5">
            <AlertTriangle className="w-3.5 h-3.5 shrink-0" />
            {t('override.runningWarning', { app: overrideTarget.runningApp })}
          </p>
        ) : null}

        {overrideTarget.cloudSynced ? (
          <p className="text-xs text-review mt-2 flex items-center gap-1.5">
            <AlertTriangle className="w-3.5 h-3.5 shrink-0" />
            {t('override.cloudWarning')}
          </p>
        ) : null}

        <label className="flex items-start gap-2.5 text-xs mt-4 cursor-pointer">
          <input
            type="checkbox"
            checked={makeBackup}
            onChange={(e) => setMakeBackup(e.target.checked)}
            className="mt-0.5 accent-brand"
          />
          <span>{t('override.backupCheckbox')}</span>
        </label>

        <label className="flex items-start gap-2.5 text-xs mt-2.5 cursor-pointer">
          <input
            type="checkbox"
            checked={understood}
            onChange={(e) => setUnderstood(e.target.checked)}
            className="mt-0.5 accent-notrec"
          />
          <span>{t('override.understandCheckbox')}</span>
        </label>

        <div className="text-xs text-muted mt-3.5">{t('override.typeDelete')}</div>
        <input
          type="text"
          value={typed}
          onChange={(e) => setTyped(e.target.value)}
          placeholder="DELETE"
          className="w-full mt-1.5 px-3 py-2 rounded-btn border border-border bg-bg text-text text-sm"
        />

        {backupErr ? (
          <p className="text-xs text-notrec mt-2">Backup failed: {backupErr}</p>
        ) : null}

        <div className="flex justify-end gap-2.5 mt-4">
          <Button variant="secondary" onClick={closeOverride} autoFocus>
            {t('override.keepIt')}
          </Button>
          <Button variant="danger" disabled={!canConfirm} onClick={() => void handleConfirm()}>
            {backingUp ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : null}
            {t('override.allowDeleting')}
          </Button>
        </div>
      </div>
    </div>
  );
}
