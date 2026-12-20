import {
  AppWindow,
  BarChart3,
  Boxes,
  Clock,
  Code2,
  Copy,
  Cpu,
  FlaskConical,
  FolderTree,
  LayoutGrid,
  Moon,
  RefreshCw,
  RotateCcw,
  Settings,
  ShieldCheck,
  Sun,
} from 'lucide-react';
import type { ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { NavLink, useLocation, useNavigate } from 'react-router-dom';
import { ActionConfirmModal } from '@/components/ActionConfirmModal';
import { BrandMark } from '@/components/BrandMark';
import { InfoDrawer } from '@/components/InfoDrawer';
import { Notice } from '@/components/Notice';
import { OverrideDialog } from '@/components/OverrideDialog';
import { ReviewCleanPreviewModal } from '@/components/ReviewCleanPreviewModal';
import { ScanPreviewModal } from '@/components/ScanPreviewModal';
import { SelectionCart } from '@/components/SelectionCart';
import { formatBytes, formatCount, formatRelativeTime } from '@/lib/format';
import { cn } from '@/lib/utils';
import { isSandboxSummary, useScanStore } from '@/stores/scanStore';
import { useSettingsStore } from '@/stores/settingsStore';

interface NavEntry {
  to: string;
  key: string;
  icon: typeof LayoutGrid;
}

interface NavSection {
  labelKey?: string;
  items: NavEntry[];
}

const NAV_SECTIONS: NavSection[] = [
  { items: [{ to: '/', key: 'dashboard', icon: LayoutGrid }] },
  {
    labelKey: 'navSection.cleanUp',
    items: [
      { to: '/smart-clean', key: 'smartClean', icon: ShieldCheck },
      { to: '/large-old', key: 'largeOld', icon: BarChart3 },
      { to: '/duplicates', key: 'duplicates', icon: Copy },
      { to: '/apps', key: 'apps', icon: AppWindow },
      { to: '/categories', key: 'categories', icon: Boxes },
    ],
  },
  {
    labelKey: 'navSection.developers',
    items: [
      { to: '/dev-projects', key: 'devProjects', icon: Code2 },
      { to: '/ai-tools', key: 'aiTools', icon: Cpu },
    ],
  },
  {
    labelKey: 'navSection.explore',
    items: [{ to: '/explorer', key: 'explorer', icon: FolderTree }],
  },
];

const FOOTER_NAV: NavEntry[] = [
  { to: '/history', key: 'history', icon: Clock },
  { to: '/settings', key: 'settings', icon: Settings },
];

const ALL_NAV = [...NAV_SECTIONS.flatMap((s) => s.items), ...FOOTER_NAV];

function SideLink({ item }: { item: NavEntry }) {
  const { t } = useTranslation();
  const Icon = item.icon;
  return (
    <NavLink
      to={item.to}
      end={item.to === '/'}
      className={({ isActive }) =>
        cn(
          'group relative flex items-center gap-2.5 px-2.5 h-9 rounded-btn text-[13.5px] transition-colors',
          isActive
            ? 'bg-surface-2 text-text font-semibold'
            : 'text-muted hover:bg-surface-2/60 hover:text-text'
        )
      }
    >
      {({ isActive }) => (
        <>
          <span
            className={cn(
              'absolute left-0 top-2 bottom-2 w-[3px] rounded-r-full transition-colors',
              isActive ? 'bg-brand' : 'bg-transparent'
            )}
          />
          <Icon
            className={cn('w-[17px] h-[17px] shrink-0', isActive ? 'text-brand' : '')}
            strokeWidth={1.8}
          />
          <span className="truncate">{t(`nav.${item.key}`)}</span>
        </>
      )}
    </NavLink>
  );
}

export function Layout({ children }: { children: ReactNode }) {
  const { t } = useTranslation();
  const location = useLocation();
  const navigate = useNavigate();
  const theme = useSettingsStore((s) => s.theme);
  const language = useSettingsStore((s) => s.language);
  const sandboxMode = useSettingsStore((s) => s.sandboxMode);
  const toggleTheme = useSettingsStore((s) => s.toggleTheme);
  const setLanguage = useSettingsStore((s) => s.setLanguage);

  const summary = useScanStore((s) => s.summary);
  const scanning = useScanStore((s) => s.scanning);
  const startScan = useScanStore((s) => s.startScan);
  const startSandboxScan = useScanStore((s) => s.startSandboxScan);
  const resetScan = useScanStore((s) => s.resetScan);

  const currentNav =
    ALL_NAV.find((n) =>
      n.to === '/' ? location.pathname === '/' : location.pathname.startsWith(n.to)
    ) ?? ALL_NAV[0];

  const rescan = () => {
    if (!summary) return;
    if (isSandboxSummary(summary)) void startSandboxScan();
    else void startScan(summary.mode, summary.roots);
  };

  return (
    <div className="h-screen flex overflow-hidden bg-bg text-text">
      <aside className="w-[236px] shrink-0 bg-surface border-r border-border flex flex-col">
        <div className="px-4 pt-5 pb-4">
          <BrandMark size="sm" />
        </div>

        <nav className="flex-1 overflow-y-auto px-3 pb-3 space-y-4" aria-label="Main">
          {NAV_SECTIONS.map((section, idx) => (
            <div key={section.labelKey ?? idx} className="space-y-0.5">
              {section.labelKey ? (
                <div className="eyebrow px-2.5 pb-1 text-[10.5px] text-faint">{t(section.labelKey)}</div>
              ) : null}
              {section.items.map((item) => (
                <SideLink key={item.to} item={item} />
              ))}
            </div>
          ))}
        </nav>

        <div className="px-3 pb-3 space-y-0.5 border-t border-border pt-3">
          {FOOTER_NAV.map((item) => (
            <SideLink key={item.to} item={item} />
          ))}
        </div>

        <div className="mx-3 mb-3 rounded-[12px] border border-border bg-bg/60 p-3 text-xs">
          {summary ? (
            <>
              <div className="flex items-center justify-between gap-2">
                <span className="text-muted">
                  {t('app.lastScan', { time: formatRelativeTime(summary.finished_at, language) })}
                </span>
                <span className="w-1.5 h-1.5 rounded-full bg-safe" aria-hidden="true" />
              </div>
              <div className="mt-1 font-semibold text-text truncate" title={summary.roots.join(', ')}>
                {summary.roots.join(', ')}
                <span className="font-normal text-muted">
                  {' · '}
                  {t('app.filesShort', { formattedCount: formatCount(summary.total_files, language) })}
                </span>
              </div>
              <div className="mt-0.5 text-muted">
                {t('app.sidebarReclaim', { size: formatBytes(summary.by_safety.safe) })}
              </div>
            </>
          ) : (
            <div className="text-muted leading-snug">{t('app.notScannedYet')}</div>
          )}

          <div className="mt-2.5 flex gap-1.5">
            <button
              type="button"
              disabled={scanning}
              onClick={() => void startScan('quick')}
              className="flex-1 h-8 px-2 rounded-[8px] bg-brand text-[var(--brand-fg)] font-semibold hover:brightness-[1.06] disabled:opacity-50 transition"
            >
              {t('app.quickScanShort')}
            </button>
            <button
              type="button"
              disabled={scanning}
              onClick={() => void startScan('full')}
              title={t('app.runFullScan')}
              className="h-8 px-2.5 rounded-[8px] border border-border text-muted hover:text-text hover:border-[var(--border-strong)] disabled:opacity-50 transition-colors"
            >
              {t('app.fullScanShort')}
            </button>
          </div>
        </div>
      </aside>

      <div className="flex-1 flex flex-col min-w-0">
        <header className="h-[64px] shrink-0 border-b border-border flex items-center px-7 gap-3 bg-bg">
          <div className="mr-auto min-w-0">
            <h1 className="font-display text-[19px] font-semibold leading-tight truncate">
              {t(`nav.${currentNav.key}`)}
            </h1>
            <p className="text-xs text-muted truncate">{t(`pageDesc.${currentNav.key}`)}</p>
          </div>

          <div className="flex items-center gap-1.5">
            {summary ? (
              <>
                <button
                  type="button"
                  disabled={scanning}
                  onClick={rescan}
                  title={t('app.rescanHint')}
                  className="chip h-8"
                >
                  <RefreshCw className={cn('w-3.5 h-3.5', scanning && 'animate-spin')} />
                  <span>{t('app.refreshBtn')}</span>
                </button>
                <button
                  type="button"
                  disabled={scanning}
                  onClick={() => {
                    resetScan();
                    navigate('/');
                  }}
                  title={t('app.resetHint')}
                  className="chip h-8"
                >
                  <RotateCcw className="w-3.5 h-3.5" />
                  <span>{t('app.resetHomeBtn')}</span>
                </button>
                <span className="w-px h-5 bg-border mx-1" aria-hidden="true" />
              </>
            ) : null}

            <div
              role="group"
              aria-label={t('settings.language')}
              className="inline-flex h-8 items-center rounded-full border border-border p-0.5 text-xs"
            >
              {(['en', 'bn'] as const).map((lng) => (
                <button
                  key={lng}
                  type="button"
                  onClick={() => setLanguage(lng)}
                  aria-pressed={language === lng}
                  className={cn(
                    'h-full px-2.5 rounded-full transition-colors',
                    language === lng
                      ? 'bg-brand/15 text-brand font-semibold'
                      : 'text-muted hover:text-text'
                  )}
                >
                  {lng === 'en' ? 'EN' : 'বাং'}
                </button>
              ))}
            </div>

            <button
              type="button"
              onClick={toggleTheme}
              aria-label={theme === 'dark' ? t('settings.light') : t('settings.dark')}
              title={theme === 'dark' ? t('settings.light') : t('settings.dark')}
              className="w-8 h-8 rounded-full border border-border grid place-items-center text-muted hover:text-text hover:border-[var(--border-strong)] transition-colors"
            >
              {theme === 'dark' ? (
                <Sun className="w-4 h-4" strokeWidth={1.8} />
              ) : (
                <Moon className="w-4 h-4" strokeWidth={1.8} />
              )}
            </button>
          </div>
        </header>

        <main className="flex-1 overflow-y-auto">
          <div className="max-w-[1240px] mx-auto px-7 pt-6 pb-32">
            {sandboxMode ? (
              <Notice
                tone="warn"
                className="mb-5"
                action={
                  <button
                    type="button"
                    disabled={scanning}
                    onClick={() => void startSandboxScan()}
                    className="inline-flex items-center gap-1.5 h-7 px-3 rounded-[8px] bg-review text-[#1d1405] text-xs font-semibold hover:brightness-105 disabled:opacity-50"
                  >
                    <FlaskConical className="w-3.5 h-3.5" />
                    {t('app.scanSandboxBtn')}
                  </button>
                }
              >
                <span className="font-semibold">{t('app.sandboxTitle')}</span>{' '}
                <span className="text-muted">{t('app.sandboxBanner')}</span>
              </Notice>
            ) : null}
            <div key={location.pathname} className="animate-rise">
              {children}
            </div>
          </div>
        </main>
      </div>

      <SelectionCart />
      <InfoDrawer />
      <OverrideDialog />
      <ReviewCleanPreviewModal />
      <ScanPreviewModal />
      <ActionConfirmModal />
    </div>
  );
}
