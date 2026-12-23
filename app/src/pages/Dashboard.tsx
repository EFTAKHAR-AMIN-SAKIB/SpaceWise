import { useNavigate } from 'react-router-dom';
import { useTranslation } from 'react-i18next';
import {
  Archive,
  ArrowRight,
  Camera,
  Clock,
  Copy,
  Download,
  Film,
  HardDrive,
  Image,
  ListChecks,
  Package,
  Play,
  ScanSearch,
  Sparkles,
  Undo2,
} from 'lucide-react';
import { DriveCard } from '@/components/DriveCard';
import { ErrorState } from '@/components/ErrorState';
import { GrowthCard } from '@/components/GrowthCard';
import { Notice } from '@/components/Notice';
import { SAFETY_COLOR_VAR, SAFETY_ICONS } from '@/components/SafetyBadge';
import { SafetyBar } from '@/components/SafetyBar';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { formatBytes, formatCount } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useScanStore } from '@/stores/scanStore';
import { useSettingsStore } from '@/stores/settingsStore';
import type { Category, Safety } from '@/types/generated';

type TileId = Category | 'LargeFiles' | 'Duplicates';

const DASHBOARD_TILES: { id: TileId; color: string; route: string; icon: typeof Camera }[] = [
  { id: 'Screenshots', color: 'var(--cat-1)', route: '/categories?cat=Screenshots', icon: Camera },
  { id: 'Downloads', color: 'var(--cat-2)', route: '/categories?cat=Downloads', icon: Download },
  { id: 'Videos', color: 'var(--cat-3)', route: '/categories?cat=Videos', icon: Film },
  { id: 'Photos', color: 'var(--cat-4)', route: '/categories?cat=Photos', icon: Image },
  { id: 'Installers', color: 'var(--cat-5)', route: '/categories?cat=Installers', icon: Package },
  { id: 'Archives', color: 'var(--cat-6)', route: '/categories?cat=Archives', icon: Archive },
  { id: 'LargeFiles', color: 'var(--cat-7)', route: '/large-old?tab=large', icon: HardDrive },
  { id: 'Duplicates', color: 'var(--cat-8)', route: '/duplicates', icon: Copy },
];

const SAFETY_CARDS: { safety: Exclude<Safety, 'locked'>; key: string }[] = [
  { safety: 'safe', key: 'safe' },
  { safety: 'rebuildable', key: 'rebuildable' },
  { safety: 'review', key: 'review' },
  { safety: 'not_recommended', key: 'notRec' },
];

/** Soft tinted background for an icon tile, derived from any CSS color. */
const tint = (color: string, pct = 14) => `color-mix(in srgb, ${color} ${pct}%, transparent)`;

function DrivePicker() {
  const { t } = useTranslation();
  const selectedDrives = useSettingsStore((s) => s.selectedDrives);
  const toggleDrive = useSettingsStore((s) => s.toggleDrive);
  const selectAllDrives = useSettingsStore((s) => s.selectAllDrives);
  const drives = useScanStore((s) => s.drives);
  const drivesLoading = useScanStore((s) => s.drivesLoading);
  const scanning = useScanStore((s) => s.scanning);
  const startScan = useScanStore((s) => s.startScan);

  return (
    <div className="space-y-3">
      <div className="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-3 gap-3">
        {drivesLoading
          ? [1, 2].map((n) => (
              <div key={n} className="h-[118px] rounded-card border border-border bg-surface-2/50 animate-pulse" />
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

      {!drivesLoading && drives.length > 0 ? (
        <div className="flex flex-col lg:flex-row lg:items-center gap-3 rounded-card border border-border bg-surface px-4 py-3.5">
          <div className="flex-1 min-w-0">
            <div className="flex flex-wrap items-center gap-2 text-sm">
              <span className="text-muted">{t('dashboard.selectedDrivesLabel')}</span>
              {selectedDrives.map((d) => (
                <span
                  key={d}
                  className="px-2 py-0.5 rounded-md bg-brand/12 text-brand font-semibold text-xs border border-brand/25"
                >
                  {d}
                </span>
              ))}
              {drives.length > 1 && selectedDrives.length < drives.length ? (
                <button
                  type="button"
                  onClick={() => selectAllDrives(drives.map((d) => d.letter))}
                  className="text-xs font-medium text-brand hover:underline underline-offset-2"
                >
                  {t('dashboard.selectAllDrives')}
                </button>
              ) : null}
            </div>
            <p className="text-xs text-muted mt-1">{t('dashboard.scanModesHint')}</p>
          </div>

          <div className="flex flex-wrap gap-2 shrink-0">
            <Button variant="primary" size="lg" disabled={scanning} onClick={() => void startScan('quick')}>
              <Play className="w-4 h-4" fill="currentColor" />
              {t('app.runQuickScan')}
            </Button>
            <Button variant="secondary" size="lg" disabled={scanning} onClick={() => void startScan('full')}>
              {t('app.runFullScan')}
            </Button>
          </div>
        </div>
      ) : null}
    </div>
  );
}

function Welcome() {
  const { t } = useTranslation();
  const steps = [
    { icon: ScanSearch, title: t('welcome.step1Title'), desc: t('welcome.step1Desc') },
    { icon: ListChecks, title: t('welcome.step2Title'), desc: t('welcome.step2Desc') },
    { icon: Undo2, title: t('welcome.step3Title'), desc: t('welcome.step3Desc') },
  ];

  return (
    <div className="space-y-6">
      <div className="pt-2">
        <div className="eyebrow text-brand">{t('welcome.eyebrow')}</div>
        <h2 className="font-display text-[30px] leading-[1.15] font-semibold tracking-[-0.01em] mt-2 max-w-[640px]">
          {t('welcome.title')}
        </h2>
        <p className="text-[15px] text-muted mt-2.5 max-w-[620px] leading-relaxed">{t('welcome.subtitle')}</p>
      </div>

      <DrivePicker />

      <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
        {steps.map((step, idx) => {
          const Icon = step.icon;
          return (
            <div key={step.title} className="rounded-card border border-border border-dashed p-4">
              <div className="flex items-center gap-2.5">
                <span className="w-7 h-7 rounded-full bg-surface-2 border border-border grid place-items-center text-xs font-semibold text-muted">
                  {idx + 1}
                </span>
                <Icon className="w-4 h-4 text-brand" strokeWidth={1.9} />
                <span className="font-semibold text-sm">{step.title}</span>
              </div>
              <p className="text-xs text-muted mt-2 leading-relaxed">{step.desc}</p>
            </div>
          );
        })}
      </div>
    </div>
  );
}

export function Dashboard() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const lang = useSettingsStore((s) => s.language);
  const drivesError = useScanStore((s) => s.drivesError);
  const summary = useScanStore((s) => s.summary);
  const scanError = useScanStore((s) => s.scanError);

  const errors = (
    <>
      {drivesError ? <ErrorState title={t('errors.drives')} message={drivesError} /> : null}
      {scanError ? <ErrorState title={t('errors.scan')} message={scanError} /> : null}
    </>
  );

  if (!summary) {
    return (
      <div className="space-y-4">
        {errors}
        <Welcome />
      </div>
    );
  }

  const getTileStats = (id: TileId) => {
    if (id === 'LargeFiles') return { bytes: summary.large_files_bytes, count: summary.large_files_count };
    if (id === 'Duplicates') return null;
    const found = summary.by_category.find((c) => c.category === id);
    return { bytes: found?.bytes ?? 0, count: found?.count ?? 0 };
  };

  const safeBytes = summary.by_safety.safe;
  const rebuildBytes = summary.by_safety.rebuildable;
  const tidy = summary.reclaimable_bytes === 0;
  const maxHog = Math.max(1, summary.top_folders[0]?.size_on_disk ?? 1);

  return (
    <div className="space-y-6">
      {errors}

      {/* Hero */}
      <section className="rounded-[18px] border border-border bg-surface overflow-hidden">
        <div className="flex flex-col lg:flex-row gap-6 p-6">
          <div className="flex-1 min-w-0">
            <div className="eyebrow">
              {t('dashboard.heroEyebrow', { roots: summary.roots.join(', ') })}
            </div>
            {tidy ? (
              <>
                <div className="font-display text-[34px] leading-tight font-semibold mt-2 flex items-center gap-3">
                  <Sparkles className="w-7 h-7 text-brand" />
                  {t('dashboard.tidyTitle')}
                </div>
                <p className="text-sm text-muted mt-1.5">{t('dashboard.tidyDesc')}</p>
              </>
            ) : (
              <>
                <div className="flex items-baseline gap-3 mt-2 flex-wrap">
                  <span className="font-display text-[46px] leading-none font-semibold tracking-[-0.02em] tabular-nums">
                    {formatBytes(summary.reclaimable_bytes)}
                  </span>
                  <span className="text-[15px] text-muted">{t('dashboard.heroSubtitle')}</span>
                </div>
                <p className="text-[13px] text-muted mt-2.5">
                  {t('dashboard.heroBreakdown', {
                    safe: formatBytes(safeBytes),
                    rebuild: formatBytes(rebuildBytes),
                  })}
                </p>
              </>
            )}
            <SafetyBar
              safeBytes={safeBytes}
              rebuildableBytes={rebuildBytes}
              reviewBytes={summary.by_safety.review}
              notRecBytes={summary.by_safety.not_recommended}
            />
          </div>

          <div className="flex flex-col gap-2 lg:w-[250px] shrink-0 lg:border-l lg:border-border lg:pl-6 justify-center">
            <Button variant="primary" size="lg" onClick={() => navigate('/smart-clean?tab=safe')}>
              {t('dashboard.reviewSafeBtn', { size: formatBytes(safeBytes) })}
              <ArrowRight className="w-4 h-4" />
            </Button>
            <Button variant="secondary" onClick={() => navigate('/explorer')}>
              {t('dashboard.seeEverythingBtn')}
            </Button>
            <p className="text-[11.5px] text-muted text-center mt-1 leading-snug">
              {t('dashboard.weExplain')}
            </p>
          </div>
        </div>
      </section>

      {summary.access_denied_count > 0 ? (
        <Notice tone="warn" action={
          <Button size="sm" variant="ghost" onClick={() => navigate('/settings')}>
            {t('nav.settings')}
          </Button>
        }>
          {t('app.accessDeniedNote', { count: summary.access_denied_count })}
        </Notice>
      ) : null}

      {/* Safety levels */}
      <section>
        <h2 className="font-display text-[16px] font-semibold mb-3">{t('dashboard.byLevelTitle')}</h2>
        <div className="grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-4 gap-3">
          {SAFETY_CARDS.map(({ safety, key }) => {
            const Icon = SAFETY_ICONS[safety];
            const color = SAFETY_COLOR_VAR[safety];
            const bytes =
              safety === 'safe'
                ? summary.by_safety.safe
                : safety === 'rebuildable'
                  ? summary.by_safety.rebuildable
                  : safety === 'review'
                    ? summary.by_safety.review
                    : summary.by_safety.not_recommended;
            return (
              <Card
                key={safety}
                onClick={() => navigate(`/smart-clean?tab=${safety}`)}
                className="relative overflow-hidden pl-5"
              >
                <span className="absolute left-0 top-0 bottom-0 w-[3px]" style={{ backgroundColor: color }} />
                <div className="flex items-center gap-2 text-xs font-semibold" style={{ color }}>
                  <Icon className="w-3.5 h-3.5" strokeWidth={2.1} />
                  {t(`dashboard.impactCards.${key}Title`)}
                </div>
                <div className="font-display text-[22px] font-semibold tabular-nums mt-1.5">
                  {formatBytes(bytes)}
                </div>
                <p className="text-xs text-muted mt-1 leading-relaxed">
                  {t(`dashboard.impactCards.${key}Desc`)}
                </p>
              </Card>
            );
          })}
        </div>
      </section>

      {/* Categories + biggest folders */}
      <section className="grid grid-cols-1 xl:grid-cols-5 gap-6">
        <div className="xl:col-span-3">
          <h2 className="font-display text-[16px] font-semibold mb-3">{t('dashboard.categories')}</h2>
          <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
            {DASHBOARD_TILES.map((tile) => {
              const Icon = tile.icon;
              const stats = getTileStats(tile.id);
              return (
                <Card key={tile.id} onClick={() => navigate(tile.route)} className="flex flex-col gap-1 p-4">
                  <div
                    className="w-9 h-9 rounded-[10px] grid place-items-center mb-1.5"
                    style={{ backgroundColor: tint(tile.color), color: tile.color }}
                  >
                    <Icon className="w-[18px] h-[18px]" strokeWidth={1.8} />
                  </div>
                  <span className="text-xs text-muted">{t(`cat.${tile.id}`)}</span>
                  {stats ? (
                    <>
                      <b className="font-display text-[17px] font-semibold tabular-nums">
                        {formatBytes(stats.bytes)}
                      </b>
                      <span className="text-[11.5px] text-faint">
                        {tile.id === 'LargeFiles'
                          ? t('dashboard.largeFilesSuffix', { formattedCount: formatCount(stats.count, lang) })
                          : t('dashboard.filesCount', { formattedCount: formatCount(stats.count, lang) })}
                      </span>
                    </>
                  ) : (
                    <>
                      <b className="font-display text-[15px] font-semibold text-brand inline-flex items-center gap-1">
                        {t('dashboard.findDuplicates')}
                        <ArrowRight className="w-3.5 h-3.5" />
                      </b>
                      <span className="text-[11.5px] text-faint">{t('dashboard.findDuplicatesDesc')}</span>
                    </>
                  )}
                </Card>
              );
            })}
          </div>
        </div>

        <div className="xl:col-span-2">
          <h2 className="font-display text-[16px] font-semibold mb-3">{t('dashboard.biggestUsers')}</h2>
          <Card className="py-2 px-4">
            {summary.top_folders.length === 0 ? (
              <p className="text-xs text-muted py-3">{t('dashboard.noFolders')}</p>
            ) : (
              summary.top_folders.slice(0, 8).map((hog) => (
                <button
                  type="button"
                  key={hog.node_id}
                  onClick={() => navigate('/explorer')}
                  title={hog.path}
                  className="w-full flex items-center gap-3 py-2.5 border-b border-border last:border-b-0 text-left group"
                >
                  <span
                    className="w-1.5 h-1.5 rounded-full shrink-0"
                    style={{ backgroundColor: SAFETY_COLOR_VAR[hog.safety] }}
                  />
                  <span className="w-[120px] text-[13px] truncate group-hover:text-brand transition-colors">
                    {hog.name}
                  </span>
                  <div className="flex-1 h-1.5 bg-surface-2 rounded-full overflow-hidden">
                    <div
                      className="h-full rounded-full opacity-80"
                      style={{
                        width: `${Math.max(2, Math.round((hog.size_on_disk / maxHog) * 100))}%`,
                        backgroundColor: SAFETY_COLOR_VAR[hog.safety],
                      }}
                    />
                  </div>
                  <b className="text-[13px] font-semibold tabular-nums w-[72px] text-right">
                    {formatBytes(hog.size_on_disk)}
                  </b>
                </button>
              ))
            )}
          </Card>
        </div>
      </section>

      <GrowthCard scanId={summary.scan_id} />

      {/* Shortcuts */}
      <section>
        <h2 className="font-display text-[16px] font-semibold mb-3">{t('dashboard.quickCleanupTitle')}</h2>
        <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
          {[
            { route: '/large-old?tab=old', icon: Clock, color: 'var(--review)', title: 'quickOldFiles', desc: 'quickOldDesc' },
            { route: '/categories?cat=Screenshots', icon: Camera, color: 'var(--cat-1)', title: 'quickScreenshots', desc: 'quickScreenshotsDesc' },
            { route: '/categories?cat=Downloads', icon: Download, color: 'var(--cat-2)', title: 'quickDownloads', desc: 'quickDownloadsDesc' },
          ].map((s) => {
            const Icon = s.icon;
            return (
              <Card key={s.route} onClick={() => navigate(s.route)} className="flex items-center gap-3 p-4">
                <div
                  className="w-9 h-9 rounded-[10px] grid place-items-center shrink-0"
                  style={{ backgroundColor: tint(s.color), color: s.color }}
                >
                  <Icon className="w-[18px] h-[18px]" strokeWidth={1.8} />
                </div>
                <div className="min-w-0 flex-1">
                  <div className="text-sm font-semibold">{t(`dashboard.${s.title}`)}</div>
                  <div className="text-xs text-muted truncate">{t(`dashboard.${s.desc}`)}</div>
                </div>
                <ArrowRight className="w-4 h-4 text-faint shrink-0" />
              </Card>
            );
          })}
        </div>
      </section>

      {/* Drives */}
      <section className={cn('pt-2')}>
        <h2 className="font-display text-[16px] font-semibold mb-1">{t('dashboard.drivesTitle')}</h2>
        <p className="text-xs text-muted mb-3">{t('dashboard.clickDriveHint')}</p>
        <DrivePicker />
      </section>
    </div>
  );
}
