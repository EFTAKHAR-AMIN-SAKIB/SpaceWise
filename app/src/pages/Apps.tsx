import { AppWindow, FlaskConical, Loader2, RefreshCw, Search, ShieldCheck } from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AppRow } from '@/components/apps/AppRow';
import { UninstallWizard } from '@/components/apps/UninstallWizard';
import { EmptyState } from '@/components/EmptyState';
import { ErrorState } from '@/components/ErrorState';
import { Notice } from '@/components/Notice';
import { Card } from '@/components/ui/Card';
import { relaunchAsAdmin } from '@/lib/api';
import { resetDemoApp } from '@/lib/appsApi';
import { type AppFilter, type AppSort, filterApps, sortApps, usageStatus } from '@/lib/appUsage';
import { formatBytes, formatCount } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useAppsStore } from '@/stores/appsStore';
import { useSettingsStore } from '@/stores/settingsStore';
import type { InstalledApp } from '@/types/generated';

const FILTERS: AppFilter[] = ['all', 'running', 'unused', 'unknown', 'large'];
const SORTS: AppSort[] = ['size', 'lastUsed', 'installed', 'name'];

function Stat({ label, value, sub, tone }: { label: string; value: string; sub: string; tone?: string }) {
  return (
    <Card className="p-4">
      <div className="text-xs text-muted">{label}</div>
      <div className={cn('font-display text-[24px] font-semibold leading-tight mt-1 tabular-nums', tone)}>{value}</div>
      <div className="text-[11.5px] text-faint mt-0.5">{sub}</div>
    </Card>
  );
}

export function Apps() {
  const { t } = useTranslation();
  const language = useSettingsStore((s) => s.language);
  const sandboxMode = useSettingsStore((s) => s.sandboxMode);
  const isAdmin = useSettingsStore((s) => s.isAdmin);
  const { apps, loaded, loading, measuring, error, load } = useAppsStore();

  const [filter, setFilter] = useState<AppFilter>('all');
  const [sort, setSort] = useState<AppSort>('size');
  const [query, setQuery] = useState('');
  const [wizardApp, setWizardApp] = useState<InstalledApp | null>(null);

  useEffect(() => {
    if (!loaded) void load();
  }, [loaded, load]);

  const stats = useMemo(() => {
    const now = Date.now();
    const unused = apps.filter((a) => usageStatus(a, now) === 'unused' && a.safety !== 'locked');
    // Apps that share one folder (OneDrive and its Photos app) count once in the total.
    const folders = new Map(apps.map((a) => [a.install_dir?.toLowerCase() ?? a.id, a.size_bytes]));
    return {
      total: [...folders.values()].reduce((s, bytes) => s + bytes, 0),
      running: apps.filter((a) => a.running).length,
      unused: unused.length,
      unusedSize: unused.reduce((s, a) => s + a.size_bytes, 0),
      unknown: apps.filter((a) => usageStatus(a, now) === 'unknown').length,
    };
  }, [apps]);

  const visible = useMemo(() => sortApps(filterApps(apps, filter, query), sort), [apps, filter, query, sort]);
  const count = (n: number) => formatCount(n, language);

  const handleWizardClose = (changed: boolean) => {
    setWizardApp(null);
    if (changed) void load();
  };

  if (error && apps.length === 0) {
    return (
      <ErrorState
        title={t('apps.errorTitle')}
        message={error}
        action={
          <button type="button" className="chip h-8" onClick={() => void load()}>
            <RefreshCw className="w-3.5 h-3.5" />
            {t('apps.refresh')}
          </button>
        }
      />
    );
  }

  return (
    <div className="space-y-4">
      <Notice tone="calm">{t('apps.intro')}</Notice>

      {sandboxMode ? (
        <Notice
          tone="warn"
          action={
            <button
              type="button"
              className="chip h-7"
              disabled={loading}
              onClick={() => void resetDemoApp().then(load).catch(() => {})}
            >
              <FlaskConical className="w-3.5 h-3.5" />
              {t('apps.resetDemo')}
            </button>
          }
        >
          {t('apps.sandboxNotice')}
        </Notice>
      ) : null}

      {!sandboxMode && !isAdmin ? (
        <Notice
          tone="info"
          action={
            <button type="button" className="chip h-7" onClick={() => void relaunchAsAdmin().catch(() => {})}>
              <ShieldCheck className="w-3.5 h-3.5" />
              {t('apps.adminRestart')}
            </button>
          }
        >
          {t('apps.adminNotice')}
        </Notice>
      ) : null}

      <div className="grid grid-cols-2 lg:grid-cols-4 gap-3">
        <Stat
          label={t('apps.statInstalled')}
          value={count(apps.length)}
          sub={t('apps.statInstalledSub', { size: formatBytes(stats.total) })}
        />
        <Stat label={t('apps.statRunning')} value={count(stats.running)} sub={t('apps.statRunningSub')} tone="text-safe" />
        <Stat
          label={t('apps.statUnused')}
          value={count(stats.unused)}
          sub={t('apps.statUnusedSub', { size: formatBytes(stats.unusedSize) })}
          tone="text-review"
        />
        <Stat label={t('apps.statUnknown')} value={count(stats.unknown)} sub={t('apps.statUnknownSub')} />
      </div>

      <Card className="p-3">
        <div className="flex flex-wrap items-center gap-2">
          <div className="relative flex-1 min-w-[220px]">
            <Search className="w-4 h-4 text-faint absolute left-3 top-1/2 -translate-y-1/2" />
            <input
              type="search"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder={t('apps.searchPlaceholder')}
              aria-label={t('apps.searchPlaceholder')}
              className="field w-full pl-9"
            />
          </div>
          <label className="flex items-center gap-2 text-xs text-muted">
            {t('apps.sort.label')}
            <select
              value={sort}
              onChange={(e) => setSort(e.target.value as AppSort)}
              className="field h-9 py-0"
            >
              {SORTS.map((s) => (
                <option key={s} value={s}>
                  {t(`apps.sort.${s}`)}
                </option>
              ))}
            </select>
          </label>
          <button type="button" className="chip h-9" disabled={loading} onClick={() => void load()}>
            <RefreshCw className={cn('w-3.5 h-3.5', loading && 'animate-spin')} />
            {t('apps.refresh')}
          </button>
        </div>
        <div className="flex flex-wrap items-center gap-1.5 mt-2.5" role="group" aria-label={t('apps.sort.label')}>
          {FILTERS.map((f) => (
            <button
              key={f}
              type="button"
              aria-pressed={filter === f}
              onClick={() => setFilter(f)}
              className={cn('chip h-7', filter === f && 'chip-active')}
            >
              {t(`apps.filter.${f}`)}
            </button>
          ))}
          <span className="ml-auto text-xs text-faint flex items-center gap-1.5">
            {measuring ? (
              <>
                <Loader2 className="w-3.5 h-3.5 animate-spin" />
                {t('apps.measuring')}
              </>
            ) : (
              t('apps.shown', { shown: count(visible.length), total: count(apps.length) })
            )}
          </span>
        </div>
      </Card>

      {loading && apps.length === 0 ? (
        <Card className="flex items-center justify-center gap-3 py-14 text-sm text-muted">
          <Loader2 className="w-5 h-5 text-brand animate-spin" />
          {t('apps.loading')}
        </Card>
      ) : visible.length === 0 ? (
        <EmptyState
          icon={<AppWindow className="w-6 h-6" />}
          title={t('apps.emptyTitle')}
          description={t('apps.emptyDesc')}
        />
      ) : (
        <Card className="py-1 px-3">
          <div className="divide-y divide-border">
            {visible.map((app) => (
              <AppRow key={app.id} app={app} onUninstall={setWizardApp} />
            ))}
          </div>
        </Card>
      )}

      <p className="text-xs text-faint">{t('apps.storeAppsNote')}</p>

      {wizardApp ? <UninstallWizard app={wizardApp} onClose={handleWizardClose} /> : null}
    </div>
  );
}
