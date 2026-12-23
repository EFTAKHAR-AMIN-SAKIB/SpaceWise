import { ChevronDown, Info, Settings2, Trash2 } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { AppDetailsPanel } from '@/components/apps/AppDetailsPanel';
import { SafetyBadge } from '@/components/SafetyBadge';
import { Button } from '@/components/ui/Button';
import { openStoreAppSettings } from '@/lib/appsApi';
import { usageStatus } from '@/lib/appUsage';
import { formatBytes, formatRelativeTime } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useAppsStore } from '@/stores/appsStore';
import { useSettingsStore } from '@/stores/settingsStore';
import type { InstalledApp } from '@/types/generated';

const AVATAR_COLORS = ['#5FB49C', '#6C9BD2', '#D4A65A', '#C77B8E', '#8F86C9', '#5BA9B8', '#B98A64'];

function avatarColor(name: string): string {
  let h = 0;
  for (const ch of name) h = (h * 31 + ch.charCodeAt(0)) >>> 0;
  return AVATAR_COLORS[h % AVATAR_COLORS.length];
}

/** The app's real icon when Windows has one, otherwise a colored letter tile. */
export function AppAvatar({ id, name, size = 36 }: { id: string; name: string; size?: number }) {
  const icon = useAppsStore((s) => s.icons[id]);
  const [broken, setBroken] = useState(false);
  const color = avatarColor(name);
  const initial = (name.trim()[0] ?? '?').toUpperCase();
  if (icon && !broken) {
    return (
      <div
        aria-hidden="true"
        className="rounded-[10px] grid place-items-center shrink-0 bg-surface-2/70 border border-border"
        style={{ width: size, height: size }}
      >
        <img
          src={icon}
          alt=""
          draggable={false}
          onError={() => setBroken(true)}
          style={{ width: Math.round(size * 0.72), height: Math.round(size * 0.72) }}
        />
      </div>
    );
  }
  return (
    <div
      aria-hidden="true"
      className="rounded-[10px] grid place-items-center font-display font-bold shrink-0"
      style={{ width: size, height: size, backgroundColor: `${color}26`, color, fontSize: size * 0.42 }}
    >
      {initial}
    </div>
  );
}

export function UsageText({ app }: { app: InstalledApp }) {
  const { t } = useTranslation();
  const language = useSettingsStore((s) => s.language);
  const status = usageStatus(app);
  if (status === 'running') {
    return (
      <span className="inline-flex items-center gap-1.5 text-safe font-medium">
        <span className="w-1.5 h-1.5 rounded-full bg-safe" />
        {t('apps.usage.running')}
      </span>
    );
  }
  if (status === 'unknown') {
    return (
      <span className="inline-flex items-center gap-1 text-faint" title={t('apps.usage.unknownHint')}>
        {t('apps.usage.unknown')}
        <Info className="w-3 h-3" />
      </span>
    );
  }
  return (
    <span className={cn('inline-flex items-center gap-1.5', status === 'unused' ? 'text-review' : 'text-muted')}>
      {t('apps.usage.lastUsed', { time: formatRelativeTime(app.last_used_ms ?? 0, language) })}
      {status === 'unused' ? (
        <span className="px-1.5 rounded-full border border-review/30 bg-review/10 text-[10.5px] font-semibold">
          {t('apps.usage.unusedTag')}
        </span>
      ) : null}
    </span>
  );
}

interface AppRowProps {
  app: InstalledApp;
  onUninstall: (app: InstalledApp) => void;
}

export function AppRow({ app, onUninstall }: AppRowProps) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const locked = app.safety === 'locked';

  return (
    <div className="py-3 px-1.5">
      <div className="flex items-center gap-3">
        <AppAvatar id={app.id} name={app.name} />
        <button
          type="button"
          onClick={() => setOpen((v) => !v)}
          aria-expanded={open}
          className="flex-1 min-w-0 text-left group"
        >
          <div className="flex items-center gap-2 min-w-0">
            <span className="font-semibold text-[14px] truncate group-hover:text-brand transition-colors">
              {app.name}
            </span>
            {app.is_demo ? (
              <span className="shrink-0 px-1.5 rounded-full bg-review/15 text-review text-[10.5px] font-semibold">
                {t('apps.demoTag')}
              </span>
            ) : null}
            {app.method === 'store' ? (
              <span className="shrink-0 px-1.5 rounded-full border border-border bg-surface-2/70 text-muted text-[10.5px] font-medium">
                {t('apps.storeTag')}
              </span>
            ) : null}
            <ChevronDown
              className={cn('w-3.5 h-3.5 text-faint shrink-0 transition-transform', open && 'rotate-180')}
            />
          </div>
          <div className="text-xs text-muted truncate flex items-center gap-1.5 mt-0.5">
            <span className="truncate">{app.publisher ?? t(`apps.kind.${app.kind}`)}</span>
            <span aria-hidden="true">·</span>
            <UsageText app={app} />
          </div>
        </button>

        <SafetyBadge
          safety={app.safety}
          labelOverride={app.kind === 'app' ? undefined : t(`apps.kind.${app.kind}`)}
          className="hidden md:inline-flex"
        />

        <span
          className={cn(
            'min-w-[78px] text-right tabular-nums font-display font-semibold text-[14px]',
            app.size_source === 'unknown' && 'text-faint font-normal'
          )}
          title={t(`apps.size.${app.size_source}`)}
        >
          {app.size_source === 'unknown' ? '—' : formatBytes(app.size_bytes)}
          {app.size_source === 'estimated' ? <span className="text-faint">*</span> : null}
        </span>

        <Button
          size="sm"
          variant={locked ? 'ghost' : 'secondary'}
          disabled={locked}
          title={
            locked && app.lock_reason
              ? t(`apps.lock.${app.lock_reason}`)
              : app.method === 'store'
                ? t('apps.storeUninstallTip', { name: app.name })
                : undefined
          }
          onClick={() =>
            app.method === 'store' ? void openStoreAppSettings().catch(() => {}) : onUninstall(app)
          }
        >
          {app.method === 'store' ? (
            <Settings2 className="w-3.5 h-3.5" />
          ) : (
            <Trash2 className="w-3.5 h-3.5" />
          )}
          {t(app.method === 'store' ? 'apps.openWindowsSettings' : 'apps.uninstall')}
        </Button>
      </div>

      {open ? <AppDetailsPanel app={app} locked={locked} usageNode={<UsageText app={app} />} /> : null}
    </div>
  );
}
