import { AlertTriangle, Archive, Cloud, Loader2 } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { SafetyBadge } from '@/components/SafetyBadge';
import { Button } from '@/components/ui/Button';
import { Modal } from '@/components/ui/Modal';
import { backupItems, isTauriRuntime } from '@/lib/api';
import { formatBytes } from '@/lib/format';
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
  const [backupPath, setBackupPath] = useState<string | null>(null);

  const totalSize = overrideTarget?.items.reduce((sum, item) => sum + item.sizeOnDisk, 0) ?? 0;

  useEffect(() => {
    if (!overrideTarget) return;
    setMakeBackup(totalSize < FIVE_GB);
    setUnderstood(false);
    setTyped('');
    setBackingUp(false);
    setBackupErr(null);
    setBackupPath(null);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [overrideTarget]);

  if (!overrideTarget) return null;

  // Safety rule 3c: the user must type DELETE exactly.
  const canConfirm = understood && typed.trim() === 'DELETE' && !backingUp;

  const handleConfirm = async () => {
    if (!canConfirm) return;
    setBackupErr(null);

    if (makeBackup && summary && isTauriRuntime()) {
      setBackingUp(true);
      try {
        const path = await backupItems(
          summary.scan_id,
          overrideTarget.items.map((i) => i.id),
          null
        );
        setBackupPath(path);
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
    <Modal
      open
      onClose={backingUp ? undefined : closeOverride}
      dismissible={!backingUp}
      tone="danger"
      className="w-[500px]"
      labelledBy="override-title"
    >
      <div className="flex items-center justify-between gap-3">
        <SafetyBadge safety="not_recommended" size="md" />
        <span className="text-xs text-muted tabular-nums">
          {t('override.itemsSize', { count: overrideTarget.items.length, size: formatBytes(totalSize) })}
        </span>
      </div>

      <h2 id="override-title" className="font-display text-[19px] font-semibold leading-snug mt-3 mb-3">
        {t('override.title', { name: overrideTarget.title })}
      </h2>

      <div className="p-4 rounded-[12px] bg-notrec/[0.08] border border-notrec/30 text-[13px] space-y-2 leading-relaxed">
        <p>
          <b className="text-notrec">{t('override.whatWillHappen')}</b>{' '}
          <span className="text-text">{overrideTarget.impact}</span>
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
          <Cloud className="w-3.5 h-3.5 shrink-0" />
          {t('override.cloudWarning')}
        </p>
      ) : null}

      <div className="mt-4 space-y-2.5">
        <label className="flex items-start gap-2.5 text-[13px] cursor-pointer rounded-[10px] border border-border p-3 hover:border-[var(--border-strong)]">
          <input
            type="checkbox"
            checked={makeBackup}
            onChange={(e) => setMakeBackup(e.target.checked)}
            className="mt-0.5 w-4 h-4"
          />
          <span>
            <span className="font-medium inline-flex items-center gap-1.5">
              <Archive className="w-3.5 h-3.5 text-brand" />
              {t('override.backupCheckbox')}
            </span>
            <span className="block text-xs text-muted mt-0.5">
              {totalSize >= FIVE_GB ? t('override.backupLargeHint') : t('override.backupHint')}
            </span>
          </span>
        </label>

        <label className="flex items-start gap-2.5 text-[13px] cursor-pointer px-1">
          <input
            type="checkbox"
            checked={understood}
            onChange={(e) => setUnderstood(e.target.checked)}
            className="mt-0.5 w-4 h-4"
            style={{ accentColor: 'var(--notrec)' }}
          />
          <span>{t('override.understandCheckbox')}</span>
        </label>
      </div>

      <label className="block text-xs text-muted mt-4" htmlFor="override-type">
        {t('override.typeDelete')}
      </label>
      <input
        id="override-type"
        type="text"
        value={typed}
        autoComplete="off"
        spellCheck={false}
        onChange={(e) => setTyped(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === 'Enter') void handleConfirm();
        }}
        placeholder="DELETE"
        className="field w-full mt-1.5 font-mono tracking-[0.08em]"
      />

      {backupErr ? (
        <p className="text-xs text-notrec mt-2">{t('override.backupFailed', { error: backupErr })}</p>
      ) : null}
      {backupPath ? <p className="text-xs text-safe mt-2 break-all">{backupPath}</p> : null}

      <div className="flex justify-end gap-2.5 mt-5">
        <Button variant="secondary" onClick={closeOverride} disabled={backingUp} autoFocus>
          {t('override.keepIt')}
        </Button>
        <Button variant="danger" disabled={!canConfirm} onClick={() => void handleConfirm()}>
          {backingUp ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : null}
          {backingUp ? t('override.backingUp') : t('override.allowDeleting')}
        </Button>
      </div>
    </Modal>
  );
}
