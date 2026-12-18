import { Play } from 'lucide-react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { EmptyState } from '@/components/EmptyState';
import { Button } from '@/components/ui/Button';
import { useScanStore } from '@/stores/scanStore';
import { useSettingsStore } from '@/stores/settingsStore';

/** Shown on every page that needs scan results when no scan has run yet. */
export function NoScanState({ icon }: { icon: ReactNode }) {
  const { t } = useTranslation();
  const startScan = useScanStore((s) => s.startScan);
  const startSandboxScan = useScanStore((s) => s.startSandboxScan);
  const scanning = useScanStore((s) => s.scanning);
  const sandboxMode = useSettingsStore((s) => s.sandboxMode);
  return (
    <EmptyState
      icon={icon}
      title={t('app.noScanTitle')}
      description={t('app.noScanDesc')}
      action={
        <div className="flex flex-wrap justify-center gap-2.5">
          <Button variant="primary" disabled={scanning} onClick={() => void startScan('quick')}>
            <Play className="w-4 h-4" fill="currentColor" />
            {t('app.runQuickScan')}
          </Button>
          <Button variant="secondary" disabled={scanning} onClick={() => void startScan('full')}>
            {t('app.runFullScan')}
          </Button>
          {sandboxMode ? (
            <Button variant="ghost" disabled={scanning} onClick={() => void startSandboxScan()}>
              {t('app.scanSandboxBtn')}
            </Button>
          ) : null}
        </div>
      }
    />
  );
}
