import { ScanSearch } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { Button } from '@/components/ui/Button';
import { Modal } from '@/components/ui/Modal';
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

  const stats = [
    { label: t('app.filesFound'), value: formatCount(progress?.files ?? 0, lang) },
    { label: t('app.foldersFound'), value: formatCount(progress?.dirs ?? 0, lang) },
    { label: t('app.sizeFound'), value: formatBytes(progress?.bytes ?? 0) },
    { label: t('app.elapsed'), value: formatElapsed(progress?.elapsed_ms ?? 0) },
  ];

  return (
    <Modal open={scanning} dismissible={false} className="w-[540px]" labelledBy="scan-title">
      <div className="flex items-center gap-3">
        <div className="relative w-11 h-11 rounded-[12px] bg-brand/12 text-brand grid place-items-center shrink-0">
          <ScanSearch className="w-[22px] h-[22px]" strokeWidth={1.8} />
          <span className="absolute -right-0.5 -top-0.5 w-2.5 h-2.5 rounded-full bg-brand animate-pulse" />
        </div>
        <div>
          <h2 id="scan-title" className="font-display text-lg font-semibold leading-tight">
            {t('app.scanningTitle')}
          </h2>
          <p className="text-xs text-muted">{t('app.scanningReadOnly')}</p>
        </div>
      </div>

      <div className="mt-5 h-1 rounded-full bg-surface-2 overflow-hidden">
        <div
          className="h-full w-[38%] rounded-full bg-brand"
          style={{ animation: 'spacewise-indeterminate 1.4s ease-in-out infinite' }}
        />
      </div>

      <div className="grid grid-cols-4 gap-2 mt-4">
        {stats.map((s) => (
          <div key={s.label} className="rounded-[10px] bg-surface-2 px-3 py-2.5">
            <div className="text-[11px] text-muted">{s.label}</div>
            <b className="font-display text-[15px] font-semibold tabular-nums">{s.value}</b>
          </div>
        ))}
      </div>

      <div className="mt-3 font-mono text-[11px] text-faint truncate min-h-[16px]" title={progress?.current_path}>
        {progress?.current_path ? truncateMiddle(progress.current_path, 72) : '…'}
      </div>

      <div className="mt-5 flex items-center justify-between gap-3">
        <span className="text-[11.5px] text-muted">{t('app.scanCancelHint')}</span>
        <Button variant="secondary" onClick={() => void cancelScan()}>
          {t('app.cancel')}
        </Button>
      </div>
    </Modal>
  );
}
