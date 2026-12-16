import { useNavigate } from 'react-router-dom';
import { useTranslation } from 'react-i18next';
import {
  AlertTriangle,
  Archive,
  Camera,
  Copy,
  Download,
  Film,
  HardDrive,
  Image,
  Package,
  Play,
} from 'lucide-react';
import { DriveCard } from '@/components/DriveCard';
import { ErrorState } from '@/components/ErrorState';
import { SafetyBar } from '@/components/SafetyBar';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { formatBytes, formatCount } from '@/lib/format';
import { useScanStore } from '@/stores/scanStore';
import { useSettingsStore } from '@/stores/settingsStore';
import type { Category } from '@/types/generated';

const DASHBOARD_TILES: {
  id: Category | 'LargeFiles' | 'Duplicates';
  labelKey: string;
  color: string;
  route: string;
  icon: typeof Camera;
}[] = [
  { id: 'Screenshots', labelKey: 'cat.Screenshots', color: 'rgba(45, 212, 191, 0.14)', route: '/categories?cat=Screenshots', icon: Camera },
  { id: 'Downloads', labelKey: 'cat.Downloads', color: 'rgba(59, 130, 246, 0.15)', route: '/categories?cat=Downloads', icon: Download },
  { id: 'Videos', labelKey: 'cat.Videos', color: 'rgba(168, 85, 247, 0.15)', route: '/categories?cat=Videos', icon: Film },
  { id: 'Photos', labelKey: 'cat.Photos', color: 'rgba(236, 72, 153, 0.15)', route: '/categories?cat=Photos', icon: Image },
  { id: 'Installers', labelKey: 'cat.Installers', color: 'rgba(245, 158, 11, 0.14)', route: '/categories?cat=Installers', icon: Package },
  { id: 'Archives', labelKey: 'cat.Archives', color: 'rgba(148, 163, 184, 0.15)', route: '/categories?cat=Archives', icon: Archive },
  { id: 'LargeFiles', labelKey: 'cat.LargeFiles', color: 'rgba(239, 68, 68, 0.12)', route: '/large-old?tab=large', icon: HardDrive },
  { id: 'Duplicates', labelKey: 'cat.Duplicates', color: 'rgba(34, 197, 94, 0.13)', route: '/duplicates', icon: Copy },
];

const SAFETY_BAR_COLOR: Record<string, string> = {
  safe: 'var(--safe)',
  rebuildable: 'var(--rebuildable)',
  review: 'var(--review)',
  not_recommended: 'var(--notrec)',
  locked: 'var(--locked)',
};

export function Dashboard() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const lang = useSettingsStore((s) => s.language);
  const selectedDrives = useSettingsStore((s) => s.selectedDrives);
  const toggleDrive = useSettingsStore((s) => s.toggleDrive);

  const drives = useScanStore((s) => s.drives);
  const drivesLoading = useScanStore((s) => s.drivesLoading);
  const drivesError = useScanStore((s) => s.drivesError);
  const summary = useScanStore((s) => s.summary);
  const scanError = useScanStore((s) => s.scanError);
  const startScan = useScanStore((s) => s.startScan);

  const getTileStats = (id: Category | 'LargeFiles' | 'Duplicates') => {
    if (!summary) return { bytes: 0, count: 0 };
    if (id === 'LargeFiles') {
      return { bytes: summary.large_files_bytes, count: summary.large_files_count };
    }
    if (id === 'Duplicates') {
      return { bytes: 0, count: 0 };
    }
    const found = summary.by_category.find((c) => c.category === id);
    return { bytes: found?.bytes ?? 0, count: found?.count ?? 0 };
  };

  const maxHog = Math.max(1, summary?.top_folders[0]?.size_on_disk ?? 1);

  return (
    <div className="space-y-4">
      {drivesError ? <ErrorState title="Drive error" message={drivesError} /> : null}
      {scanError ? <ErrorState title="Scan error" message={scanError} /> : null}

      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        {drivesLoading
          ? [1, 2].map((n) => (
              <Card key={n} className="h-[108px] animate-pulse bg-surface-2/60" />
            ))
          : drives.map((drive) => (
              <DriveCard
                key={drive.letter}
                drive={drive}
                selected={selectedDrives.includes(drive.letter)}
                onClick={() => toggleDrive(drive.letter)}
              />
            ))}
      </div>

      {!summary ? (
        <Card
          className="flex flex-col md:flex-row items-start md:items-center gap-6"
          style={{
            background:
              'linear-gradient(135deg, rgba(45, 212, 191, 0.10), rgba(59, 130, 246, 0.08))',
          }}
        >
          <div className="flex-1 min-w-0">
            <div className="text-xl font-bold">{t('app.tagline')}</div>
            <p className="text-sm text-muted mt-1.5">{t('app.beforeScanPromise')}</p>
          </div>
          <div className="flex flex-wrap gap-2.5">
            <Button variant="primary" onClick={() => void startScan('quick')}>
              <Play className="w-4 h-4" />
              {t('app.runQuickScan')}
            </Button>
            <Button variant="secondary" onClick={() => void startScan('full')}>
              {t('app.runFullScan')}
            </Button>
          </div>
        </Card>
      ) : (
        <>
          <Card
            className="flex flex-col md:flex-row items-start md:items-center gap-6"
            style={{
              background:
                'linear-gradient(135deg, rgba(45, 212, 191, 0.10), rgba(59, 130, 246, 0.08))',
            }}
          >
            <div className="flex-1 min-w-0 w-full">
              <div className="text-muted text-sm">{t('dashboard.heroSubtitle')}</div>
              <div className="text-[40px] font-bold tracking-tight leading-tight tabular-nums mt-0.5">
                {formatBytes(summary.reclaimable_bytes || summary.total_on_disk)}
              </div>
              <SafetyBar
                safeBytes={summary.by_safety.safe}
                rebuildableBytes={summary.by_safety.rebuildable}
                reviewBytes={summary.by_safety.review}
                notRecBytes={summary.by_safety.not_recommended}
              />
            </div>

            <div className="flex flex-col gap-2.5 min-w-[230px] w-full md:w-auto">
              <Button variant="primary" onClick={() => navigate('/smart-clean?tab=safe')}>
                {t('dashboard.reviewSafeBtn', {
                  size: formatBytes(summary.by_safety.safe),
                })}
              </Button>
              <Button variant="secondary" onClick={() => navigate('/explorer')}>
                {t('dashboard.seeEverythingBtn')}
              </Button>
              <div className="text-xs text-muted text-center">{t('dashboard.weExplain')}</div>
            </div>
          </Card>

          {summary.access_denied_count > 0 ? (
            <div className="flex items-center gap-2 px-4 py-2.5 rounded-[10px] bg-review/10 border border-review/30 text-xs text-review">
              <AlertTriangle className="w-4 h-4 shrink-0" />
              <span>
                {t('app.accessDeniedNote', {
                  count: summary.access_denied_count,
                })}
              </span>
            </div>
          ) : null}

          <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
            <div className="lg:col-span-2">
              <h2 className="text-[15px] font-semibold mb-3">{t('dashboard.categories')}</h2>
              <div className="grid grid-cols-2 sm:grid-cols-4 gap-3.5">
                {DASHBOARD_TILES.map((tile) => {
                  const Icon = tile.icon;
                  const stats = getTileStats(tile.id);
                  const subtext =
                    tile.id === 'LargeFiles'
                      ? t('dashboard.largeFilesSuffix', {
                          formattedCount: formatCount(stats.count, lang),
                        })
                      : tile.id === 'Duplicates'
                        ? t('dashboard.copiesCount', {
                            formattedCount: formatCount(stats.count, lang),
                          })
                        : t('dashboard.filesCount', {
                            formattedCount: formatCount(stats.count, lang),
                          });

                  return (
                    <Card
                      key={tile.id}
                      onClick={() => navigate(tile.route)}
                      className="flex flex-col gap-1.5 cursor-pointer hover:border-muted/60 transition-colors"
                    >
                      <div
                        className="w-[34px] h-[34px] rounded-[9px] grid place-items-center mb-0.5"
                        style={{ backgroundColor: tile.color }}
                      >
                        <Icon className="w-[18px] h-[18px]" strokeWidth={1.75} />
                      </div>
                      <span className="text-xs text-muted">{t(tile.labelKey)}</span>
                      <b className="text-[18px] tabular-nums">{formatBytes(stats.bytes)}</b>
                      <span className="text-xs text-muted">{subtext}</span>
                    </Card>
                  );
                })}
              </div>
            </div>

            <div>
              <h2 className="text-[15px] font-semibold mb-3">{t('dashboard.biggestUsers')}</h2>
              <Card className="divide-y divide-border py-2">
                {summary.top_folders.map((hog) => (
                  <div
                    key={hog.node_id}
                    onClick={() => navigate('/explorer')}
                    className="flex items-center gap-3 py-2.5 cursor-pointer hover:opacity-85 transition-opacity"
                  >
                    <span className="w-[116px] text-sm truncate" title={hog.path}>
                      {hog.name}
                    </span>
                    <div className="flex-1 h-1.5 bg-surface-2 rounded-full overflow-hidden">
                      <div
                        className="h-full rounded-full"
                        style={{
                          width: `${Math.round((hog.size_on_disk / maxHog) * 100)}%`,
                          backgroundColor: SAFETY_BAR_COLOR[hog.safety] ?? 'var(--muted)',
                        }}
                      />
                    </div>
                    <b className="text-sm tabular-nums">{formatBytes(hog.size_on_disk)}</b>
                  </div>
                ))}
              </Card>
            </div>
          </div>
        </>
      )}
    </div>
  );
}
