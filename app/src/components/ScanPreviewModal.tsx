import { Loader2 } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { Button } from '@/components/ui/Button';
import { useUiStore } from '@/stores/uiStore';

export function ScanPreviewModal() {
  const { t } = useTranslation();
  const open = useUiStore((s) => s.scanModalOpen);
  const setOpen = useUiStore((s) => s.setScanModalOpen);

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-40 grid place-items-center bg-black/65 p-4"
      onClick={() => setOpen(false)}
    >
      <div
        className="w-[460px] max-w-full bg-surface border border-border rounded-[14px] p-6 text-center shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="w-14 h-14 rounded-full bg-brand/15 text-brand grid place-items-center mx-auto mb-4">
          <Loader2 className="w-7 h-7 animate-spin" />
        </div>
        <h2 className="text-lg font-semibold">{t('app.scanningTitle')}</h2>
        <p className="text-xs text-muted mt-2">{t('app.mockPreviewNotice')}</p>
        <div className="mt-5 flex justify-center">
          <Button variant="secondary" onClick={() => setOpen(false)}>
            {t('app.cancel')}
          </Button>
        </div>
      </div>
    </div>
  );
}
