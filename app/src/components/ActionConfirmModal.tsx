import { AlertTriangle, Loader2, ShieldAlert } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '@/components/ui/Button';
import { Modal } from '@/components/ui/Modal';
import { cn } from '@/lib/utils';
import { useUiStore } from '@/stores/uiStore';

export function ActionConfirmModal() {
  const { t } = useTranslation();
  const actionConfirm = useUiStore((s) => s.actionConfirm);
  const closeActionConfirm = useUiStore((s) => s.closeActionConfirm);
  const [running, setRunning] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    setRunning(false);
    setError(null);
  }, [actionConfirm]);

  if (!actionConfirm) return null;

  const handleConfirm = async () => {
    setRunning(true);
    setError(null);
    try {
      await actionConfirm.onConfirm();
      closeActionConfirm();
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setRunning(false);
    }
  };

  const Icon = actionConfirm.danger ? ShieldAlert : AlertTriangle;

  return (
    <Modal
      open
      zIndex="z-50"
      onClose={closeActionConfirm}
      dismissible={!running}
      tone={actionConfirm.danger ? 'danger' : 'default'}
      className="w-[460px] space-y-4"
      labelledBy="action-title"
    >
      <div className="flex items-start gap-3">
        <div
          className={cn(
            'w-10 h-10 rounded-[11px] grid place-items-center shrink-0',
            actionConfirm.danger ? 'bg-notrec/12 text-notrec' : 'bg-review/12 text-review'
          )}
        >
          <Icon className="w-5 h-5" />
        </div>
        <div className="min-w-0">
          <h2 id="action-title" className="font-display text-base font-semibold leading-snug">
            {actionConfirm.title}
          </h2>
          <p className="text-[13px] text-muted mt-1 leading-relaxed">{actionConfirm.description}</p>
        </div>
      </div>

      {actionConfirm.detail ? (
        <div className="p-3 rounded-[10px] bg-surface-2 border border-border text-xs text-text leading-relaxed">
          {actionConfirm.detail}
        </div>
      ) : null}

      {error ? (
        <div className="p-2.5 rounded-[10px] bg-notrec/[0.08] border border-notrec/30 text-xs text-notrec">
          {error}
        </div>
      ) : null}

      <div className="flex justify-end gap-2 pt-1">
        <Button variant="secondary" disabled={running} onClick={() => closeActionConfirm()}>
          {t('app.cancel')}
        </Button>
        <Button
          variant={actionConfirm.danger ? 'danger' : 'primary'}
          disabled={running}
          onClick={() => void handleConfirm()}
        >
          {running ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : null}
          {actionConfirm.confirmLabel}
        </Button>
      </div>
    </Modal>
  );
}
