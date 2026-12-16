import { useNavigate } from 'react-router-dom';
import { useTranslation } from 'react-i18next';
import {
  Archive,
  Camera,
  Copy,
  Download,
  Film,
  HardDrive,
  Image,
  Package,
} from 'lucide-react';
import { DriveCard } from '@/components/DriveCard';
import { SafetyBar } from '@/components/SafetyBar';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import {
  MOCK_CATEGORY_TILES,
  MOCK_DRIVES,
  MOCK_HERO_SUMMARY,
  MOCK_SPACE_HOGS,
} from '@/data/mockData';
import { formatBytes, formatCount } from '@/lib/format';
import { useSettingsStore } from '@/stores/settingsStore';

const TILE_ICONS: Record<string, typeof Camera> = {
  Screenshots: Camera,
  Downloads: Download,
  Videos: Film,
  Photos: Image,
  Installers: Package,
  Archives: Archive,
  LargeFiles: HardDrive,
  Duplicates: Copy,
};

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
  const maxHog = Math.max(1, MOCK_SPACE_HOGS[0]?.bytes ?? 1);

  return (
    <div className="space-y-4">
      <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
        {MOCK_DRIVES.map((drive) => (
          <DriveCard
            key={drive.letter}
            drive={drive}
            selected={selectedDrives.includes(drive.letter)}
            onClick={() => toggleDrive(drive.letter)}
          />
        ))}
      </div>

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
            {formatBytes(MOCK_HERO_SUMMARY.reclaimableHeadline)}
          </div>
          <SafetyBar
            safeBytes={MOCK_HERO_SUMMARY.safeBytes}
            rebuildableBytes={MOCK_HERO_SUMMARY.rebuildableBytes}
            reviewBytes={MOCK_HERO_SUMMARY.reviewBytes}
            notRecBytes={MOCK_HERO_SUMMARY.notRecBytes}
          />
        </div>

        <div className="flex flex-col gap-2.5 min-w-[230px] w-full md:w-auto">
          <Button variant="primary" onClick={() => navigate('/smart-clean?tab=safe')}>
            {t('dashboard.reviewSafeBtn', {
              size: formatBytes(MOCK_HERO_SUMMARY.safeBytes),
            })}
          </Button>
          <Button variant="secondary" onClick={() => navigate('/smart-clean')}>
            {t('dashboard.seeEverythingBtn')}
          </Button>
          <div className="text-xs text-muted text-center">{t('dashboard.weExplain')}</div>
        </div>
      </Card>

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-4">
        <div className="lg:col-span-2">
          <h2 className="text-[15px] font-semibold mb-3">{t('dashboard.categories')}</h2>
          <div className="grid grid-cols-2 sm:grid-cols-4 gap-3.5">
            {MOCK_CATEGORY_TILES.map((tile) => {
              const Icon = TILE_ICONS[tile.id] ?? Archive;
              const subtext =
                tile.id === 'LargeFiles'
                  ? t('dashboard.largeFilesSuffix', {
                      formattedCount: formatCount(tile.count, lang),
                    })
                  : tile.id === 'Duplicates'
                    ? t('dashboard.copiesCount', {
                        formattedCount: formatCount(tile.count, lang),
                      })
                    : t('dashboard.filesCount', {
                        formattedCount: formatCount(tile.count, lang),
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
                  <b className="text-[18px] tabular-nums">{formatBytes(tile.bytes)}</b>
                  <span className="text-xs text-muted">{subtext}</span>
                </Card>
              );
            })}
          </div>
        </div>

        <div>
          <h2 className="text-[15px] font-semibold mb-3">{t('dashboard.biggestUsers')}</h2>
          <Card className="divide-y divide-border py-2">
            {MOCK_SPACE_HOGS.map((hog) => (
              <div
                key={hog.name}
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
                      width: `${Math.round((hog.bytes / maxHog) * 100)}%`,
                      backgroundColor: SAFETY_BAR_COLOR[hog.safety] ?? 'var(--muted)',
                    }}
                  />
                </div>
                <b className="text-sm tabular-nums">{formatBytes(hog.bytes)}</b>
              </div>
            ))}
          </Card>
        </div>
      </div>
    </div>
  );
}
