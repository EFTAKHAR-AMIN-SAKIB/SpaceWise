import { AlertTriangle, Loader2, ShieldAlert } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '@/components/ui/Button';
import { useUiStore } from '@/stores/uiStore';

export function ActionConfirmModal() {
  const { t } = useTranslation();
  const actionConfirm = useUiStore((s) => s.actionConfirm);
  const closeActionConfirm = useUiStore((s) => s.closeActionConfirm);
  const [running, setRunning] = useState(false);
  const [error, setError] = useState<string | null>(null);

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

  return (
    <div
      className="fixed inset-0 z-50 grid place-items-center bg-black/65 backdrop-blur-sm p-4"
      onClick={() => (!running ? closeActionConfirm() : undefined)}
    >
      <div
        className="w-[460px] max-w-full bg-surface border border-border rounded-[14px] p-6 shadow-2xl space-y-4"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="flex items-start gap-3">
          <div
            className={
              actionConfirm.danger
                ? 'w-10 h-10 rounded-[10px] bg-notrec/15 text-notrec grid place-items-center shrink-0'
                : 'w-10 h-10 rounded-[10px] bg-review/15 text-review grid place-items-center shrink-0'
            }
          >
            {actionConfirm.danger ? (
              <ShieldAlert className="w-5 h-5" />
            ) : (
              <AlertTriangle className="w-5 h-5" />
            )}
          </div>
          <div className="min-w-0">
            <h2 className="text-base font-bold leading-snug">{actionConfirm.title}</h2>
            <p className="text-xs text-muted mt-1 leading-relaxed">
              {actionConfirm.description}
            </p>
          </div>
        </div>

        {actionConfirm.detail ? (
          <div className="p-3 rounded-[10px] bg-surface-2 border border-border text-xs text-text leading-relaxed">
            {actionConfirm.detail}
          </div>
        ) : null}

        {error ? (
          <div className="p-2.5 rounded-lg bg-notrec/10 border border-notrec/30 text-xs text-notrec">
            {error}
          </div>
        ) : null}

        <div className="flex justify-end gap-2 pt-1">
          <Button
            variant="secondary"
            disabled={running}
            onClick={() => closeActionConfirm()}
          >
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
      </div>
    </div>
  );
}
