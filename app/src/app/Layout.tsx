import {
  BarChart3,
  Boxes,
  Clock,
  Code2,
  Copy,
  Cpu,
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
import { OverrideDialog } from '@/components/OverrideDialog';
import { ReviewCleanPreviewModal } from '@/components/ReviewCleanPreviewModal';
import { ScanPreviewModal } from '@/components/ScanPreviewModal';
import { SelectionCart } from '@/components/SelectionCart';
import { formatCount, formatRelativeTime } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useScanStore } from '@/stores/scanStore';
import { useSettingsStore } from '@/stores/settingsStore';

interface NavEntry {
  to: string;
  labelKey: string;
  icon: typeof LayoutGrid;
}

const NAV_ITEMS: NavEntry[] = [
  { to: '/', labelKey: 'nav.dashboard', icon: LayoutGrid },
  { to: '/smart-clean', labelKey: 'nav.smartClean', icon: ShieldCheck },
  { to: '/categories', labelKey: 'nav.categories', icon: Boxes },
  { to: '/dev-projects', labelKey: 'nav.devProjects', icon: Code2 },
  { to: '/ai-tools', labelKey: 'nav.aiTools', icon: Cpu },
  { to: '/explorer', labelKey: 'nav.explorer', icon: FolderTree },
  { to: '/large-old', labelKey: 'nav.largeOld', icon: BarChart3 },
  { to: '/duplicates', labelKey: 'nav.duplicates', icon: Copy },
  { to: '/history', labelKey: 'nav.history', icon: Clock },
  { to: '/settings', labelKey: 'nav.settings', icon: Settings },
];

export function Layout({ children }: { children: ReactNode }) {
  const { t } = useTranslation();
  const location = useLocation();
  const navigate = useNavigate();
  const theme = useSettingsStore((s) => s.theme);
  const language = useSettingsStore((s) => s.language);
  const selectedDrives = useSettingsStore((s) => s.selectedDrives);
  const sandboxMode = useSettingsStore((s) => s.sandboxMode);
  const toggleTheme = useSettingsStore((s) => s.toggleTheme);
  const toggleLanguage = useSettingsStore((s) => s.toggleLanguage);
  const toggleDrive = useSettingsStore((s) => s.toggleDrive);

  const drives = useScanStore((s) => s.drives);
  const summary = useScanStore((s) => s.summary);
  const scanning = useScanStore((s) => s.scanning);
  const loadDrives = useScanStore((s) => s.loadDrives);
  const startScan = useScanStore((s) => s.startScan);
  const startSandboxScan = useScanStore((s) => s.startSandboxScan);
  const resetScan = useScanStore((s) => s.resetScan);

  const currentNav =
    NAV_ITEMS.find((n) =>
      n.to === '/' ? location.pathname === '/' : location.pathname.startsWith(n.to)
    ) ?? NAV_ITEMS[0];

  return (
    <div className="h-screen flex overflow-hidden bg-bg text-text">
      <aside className="w-[232px] shrink-0 bg-surface border-r border-border flex flex-col px-3 py-4">
        <div className="px-2 pb-5">
          <BrandMark size="sm" />
        </div>

        <nav className="flex-1 overflow-y-auto space-y-0.5">
          {NAV_ITEMS.map((item) => {
            const Icon = item.icon;
            return (
              <NavLink
                key={item.to}
                to={item.to}
                end={item.to === '/'}
                className={({ isActive }) =>
                  cn(
                    'flex items-center gap-2.5 px-2.5 py-2 rounded-btn text-sm transition-colors',
                    isActive
                      ? 'bg-brand/12 text-brand font-medium'
                      : 'text-muted hover:bg-surface-2 hover:text-text'
                  )
                }
              >
                <Icon className="w-[18px] h-[18px] shrink-0" strokeWidth={1.75} />
                <span className="truncate">{t(item.labelKey)}</span>
              </NavLink>
            );
          })}
        </nav>

        <div className="mt-3 p-3 border border-border rounded-card text-xs text-muted">
          {summary ? (
            <>
              <div>{t('app.lastScan', { time: formatRelativeTime(summary.finished_at, language) })}</div>
              <div className="mt-0.5 truncate">
                {t('app.scanSummaryReal', {
                  roots: summary.roots.join(', '),
                  formattedCount: formatCount(summary.total_files, language),
                })}
              </div>
            </>
          ) : (
            <div>{t('app.notScannedYet')}</div>
          )}

          <div className="mt-2 flex gap-1.5">
            <button
              type="button"
              onClick={() => void startScan('quick')}
              className="flex-1 py-1.5 px-2 rounded-btn bg-surface-2 text-text font-medium hover:opacity-90 transition-opacity"
            >
              {t('app.runQuickScan')}
            </button>
            <button
              type="button"
              onClick={() => void startScan('full')}
              className="py-1.5 px-2 rounded-btn border border-border text-muted hover:text-text"
            >
              Full
            </button>
          </div>

          {sandboxMode ? (
            <div className="mt-2 text-[11px] text-brand text-center font-medium">
              {t('app.sandboxMode')}
            </div>
          ) : null}
        </div>
      </aside>

      <div className="flex-1 flex flex-col min-w-0">
        <header className="h-[56px] shrink-0 border-b border-border flex items-center px-6 gap-2.5 bg-bg">
          <h1 className="text-[18px] font-semibold mr-auto truncate">{t(currentNav.labelKey)}</h1>

          <div className="flex items-center gap-2">
            {drives.map((d) => {
              const active = selectedDrives.includes(d.letter);
              return (
                <button
                  key={d.letter}
                  type="button"
                  onClick={() => toggleDrive(d.letter)}
                  className={cn(
                    'px-3 py-1 rounded-full border text-xs transition-colors',
                    active
                      ? 'border-brand text-brand bg-brand/10'
                      : 'border-border text-muted hover:text-text'
                  )}
                >
                  {d.letter} {d.label}
                </button>
              );
            })}

            <button
              type="button"
              disabled={scanning}
              onClick={() => {
                if (summary) {
                  void startScan(summary.mode);
                } else {
                  void loadDrives();
                }
              }}
              title={t('app.refreshBtn')}
              className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full border border-border text-xs text-muted hover:text-text disabled:opacity-50 transition-colors"
            >
              <RefreshCw className={cn('w-3.5 h-3.5', scanning && 'animate-spin')} />
              <span>{t('app.refreshBtn')}</span>
            </button>

            {summary ? (
              <button
                type="button"
                disabled={scanning}
                onClick={() => {
                  resetScan();
                  navigate('/');
                }}
                title={t('app.resetHomeBtn')}
                className="inline-flex items-center gap-1.5 px-3 py-1 rounded-full border border-border text-xs text-muted hover:text-text disabled:opacity-50 transition-colors"
              >
                <RotateCcw className="w-3.5 h-3.5" />
                <span>{t('app.resetHomeBtn')}</span>
              </button>
            ) : null}

            <button
              type="button"
              onClick={toggleLanguage}
              className="px-3 py-1 rounded-full border border-border text-xs text-muted hover:text-text transition-colors"
            >
              <span className={language === 'en' ? 'text-brand font-semibold' : ''}>EN</span>
              {' | '}
              <span className={language === 'bn' ? 'text-brand font-semibold' : ''}>বাং</span>
            </button>

            <button
              type="button"
              onClick={toggleTheme}
              aria-label="Toggle theme"
              className="w-8 h-8 rounded-full border border-border grid place-items-center text-muted hover:text-text transition-colors"
            >
              {theme === 'dark' ? (
                <Sun className="w-4 h-4" strokeWidth={1.75} />
              ) : (
                <Moon className="w-4 h-4" strokeWidth={1.75} />
              )}
            </button>
          </div>
        </header>

        <main className="flex-1 overflow-y-auto p-6 pb-28">
          {sandboxMode ? (
            <div className="mb-4 px-4 py-2.5 rounded-[10px] bg-review/12 border border-review/40 flex flex-wrap items-center justify-between gap-2 text-xs text-review">
              <span className="font-semibold">{t('app.sandboxBanner')}</span>
              <button
                type="button"
                onClick={() => void startSandboxScan()}
                className="px-3 py-1 rounded-btn bg-review text-[#0b0f17] font-semibold hover:opacity-90"
              >
                {t('app.scanSandboxBtn')}
              </button>
            </div>
          ) : null}
          {children}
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
