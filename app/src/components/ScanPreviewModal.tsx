import { Loader2 } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { Button } from '@/components/ui/Button';
import { formatBytes, formatCount, truncateMiddle } from '@/lib/format';
import { useScanStore } from '@/stores/scanStore';
import { useSettingsStore } from '@/stores/settingsStore';

function formatElapsed(ms: number): string {
  const sec = Math.floor(ms / 1000);
  const mins = Math.floor(sec / 60);
  const rem = sec % 60;
  return `${String(mins).padStart(2, '0')}:${String(rem).padStart(2, '0')}`;
}

export function ScanPreviewModal() {
  const { t } = useTranslation();
  const scanning = useScanStore((s) => s.scanning);
  const progress = useScanStore((s) => s.progress);
  const cancelScan = useScanStore((s) => s.cancelScan);
  const lang = useSettingsStore((s) => s.language);

  if (!scanning) return null;

  return (
    <div className="fixed inset-0 z-40 grid place-items-center bg-black/65 p-4">
      <div className="w-[520px] max-w-full bg-surface border border-border rounded-[14px] p-6 text-center shadow-2xl">
        <div className="w-14 h-14 rounded-full bg-brand/15 text-brand grid place-items-center mx-auto mb-4">
          <Loader2 className="w-7 h-7 animate-spin" />
        </div>
        <h2 className="text-lg font-semibold">{t('app.scanningTitle')}</h2>

        <div className="grid grid-cols-4 gap-2 mt-5 p-3 rounded-[10px] bg-surface-2 text-xs">
          <div>
            <div className="text-muted">{t('app.filesFound')}</div>
            <b className="text-sm tabular-nums">
              {formatCount(progress?.files ?? 0, lang)}
            </b>
          </div>
          <div>
            <div className="text-muted">{t('app.foldersFound')}</div>
            <b className="text-sm tabular-nums">
              {formatCount(progress?.dirs ?? 0, lang)}
            </b>
          </div>
          <div>
            <div className="text-muted">{t('app.sizeFound')}</div>
            <b className="text-sm tabular-nums">{formatBytes(progress?.bytes ?? 0)}</b>
          </div>
          <div>
            <div className="text-muted">{t('app.elapsed')}</div>
            <b className="text-sm tabular-nums">
              {formatElapsed(progress?.elapsed_ms ?? 0)}
            </b>
          </div>
        </div>

        <div className="mt-3 text-xs text-muted truncate min-h-[18px]">
          {progress?.current_path ? truncateMiddle(progress.current_path, 62) : '…'}
        </div>

        <div className="mt-5 flex justify-center">
          <Button variant="secondary" onClick={() => void cancelScan()}>
            {t('app.cancel')}
          </Button>
        </div>
      </div>
    </div>
  );
}
