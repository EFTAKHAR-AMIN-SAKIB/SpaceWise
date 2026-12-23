import {
  Activity,
  Camera,
  Cog,
  Contact,
  FolderKey,
  FolderOpen,
  Globe,
  KeyRound,
  Loader2,
  MapPin,
  Mic,
  Monitor,
  Power,
  ShieldAlert,
  ShieldCheck,
  ShieldQuestion,
  ShieldX,
  Users,
  UserCheck,
} from 'lucide-react';
import { useEffect } from 'react';
import { useTranslation } from 'react-i18next';
import { Button } from '@/components/ui/Button';
import { openAppLocation } from '@/lib/appsApi';
import { formatBytes, formatDay, formatRelativeDay, formatRelativeTime } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useAppsStore } from '@/stores/appsStore';
import { useSettingsStore } from '@/stores/settingsStore';
import type { InstalledApp, PrivacyCapability, SignatureStatus } from '@/types/generated';

interface AppDetailsPanelProps {
  app: InstalledApp;
  locked: boolean;
  usageNode: React.ReactNode;
}

function capabilityIcon(cap: PrivacyCapability) {
  switch (cap) {
    case 'camera':
      return Camera;
    case 'microphone':
      return Mic;
    case 'location':
      return MapPin;
    case 'contacts':
      return Contact;
    case 'screen_capture':
      return Monitor;
    case 'passkeys':
      return KeyRound;
    case 'files':
      return FolderKey;
  }
}

function SignatureBadge({ status, signer }: { status: SignatureStatus; signer: string | null }) {
  const { t } = useTranslation();
  if (status === 'verified') {
    return (
      <div className="inline-flex items-center gap-1.5 rounded-full border border-safe/30 bg-safe/10 px-2.5 py-0.5 text-[11.5px] font-medium text-safe">
        <ShieldCheck className="w-3.5 h-3.5 shrink-0" />
        <span>
          {signer
            ? t('apps.details.signatureVerifiedSigner', { signer })
            : t('apps.details.signatureVerified')}
        </span>
      </div>
    );
  }
  if (status === 'unsigned') {
    return (
      <div className="inline-flex items-center gap-1.5 rounded-full border border-review/35 bg-review/10 px-2.5 py-0.5 text-[11.5px] font-medium text-review">
        <ShieldAlert className="w-3.5 h-3.5 shrink-0" />
        <span>{t('apps.details.signatureUnsigned')}</span>
      </div>
    );
  }
  if (status === 'invalid') {
    return (
      <div className="inline-flex items-center gap-1.5 rounded-full border border-notrec/35 bg-notrec/10 px-2.5 py-0.5 text-[11.5px] font-medium text-notrec">
        <ShieldX className="w-3.5 h-3.5 shrink-0" />
        <span>
          {signer
            ? t('apps.details.signatureInvalidSigner', { signer })
            : t('apps.details.signatureInvalid')}
        </span>
      </div>
    );
  }
  return (
    <div className="inline-flex items-center gap-1.5 rounded-full border border-border bg-surface-2/60 px-2.5 py-0.5 text-[11.5px] font-medium text-muted">
      <ShieldQuestion className="w-3.5 h-3.5 shrink-0" />
      <span>{t('apps.details.signatureUnknown')}</span>
    </div>
  );
}

export function AppDetailsPanel({ app, locked, usageNode }: AppDetailsPanelProps) {
  const { t } = useTranslation();
  const language = useSettingsStore((s) => s.language);
  const details = useAppsStore((s) => s.details[app.id]);
  const loading = useAppsStore((s) => s.detailsLoading[app.id] ?? false);
  const error = useAppsStore((s) => s.detailsError[app.id] ?? null);
  const loadDetails = useAppsStore((s) => s.loadDetails);

  useEffect(() => {
    void loadDetails(app.id);
  }, [app.id, loadDetails]);

  const isStore = app.method === 'store';
  const installSourceLabel =
    app.install_date_ms && app.install_date_source !== 'unknown'
      ? t(`apps.installSource.${isStore ? 'store' : app.install_date_source}`)
      : null;
  // Without a known program folder, "nothing found" would only mean "we can't tell".
  const blind = details !== undefined && !details.can_inspect;

  return (
    <div className="mt-3 ml-[48px] rounded-[12px] border border-border bg-bg/50 p-3.5 text-[13px] space-y-3.5 animate-fade">
      <p className="leading-relaxed text-muted">
        {locked && app.lock_reason ? t(`apps.lock.${app.lock_reason}`) : t(`apps.explain.${app.kind}`)}
      </p>

      <dl className="grid grid-cols-[auto_1fr] gap-x-4 gap-y-1.5 text-xs">
        <dt className="text-faint">{t('apps.publisher')}</dt>
        <dd>{app.publisher ?? t('apps.unknownValue')}</dd>
        <dt className="text-faint">{t('apps.version')}</dt>
        <dd>{app.version ?? t('apps.unknownValue')}</dd>
        <dt className="text-faint">{t('apps.installed')}</dt>
        <dd className="flex flex-wrap items-center gap-1.5">
          <span className="font-medium text-fg">
            {app.install_date_ms ? formatDay(app.install_date_ms, language) : t('apps.unknownValue')}
          </span>
          {app.install_date_ms ? (
            <span className="text-faint">({formatRelativeDay(app.install_date_ms, language)})</span>
          ) : null}
          {installSourceLabel ? (
            <span
              title={t('apps.installSourceTip')}
              className="px-1.5 py-0.5 rounded-full border border-border bg-surface-2/60 text-[10.5px] text-muted"
            >
              {installSourceLabel}
            </span>
          ) : null}
          {app.per_user ? <span className="text-faint">· {t('apps.perUser')}</span> : null}
        </dd>
        {app.updated_ms ? (
          <>
            <dt className="text-faint">{t('apps.updated')}</dt>
            <dd>
              {formatDay(app.updated_ms, language)}{' '}
              <span className="text-faint">({formatRelativeDay(app.updated_ms, language)})</span>
            </dd>
          </>
        ) : null}
        <dt className="text-faint">{t('apps.sizeLabel')}</dt>
        <dd>
          {app.size_source === 'unknown' ? t('apps.size.unknown') : formatBytes(app.size_bytes)}
          {app.size_source === 'unknown' ? null : (
            <span className="text-faint"> · {t(`apps.size.${app.size_source}`)}</span>
          )}
        </dd>
        <dt className="text-faint">{t('apps.lastUsedLabel')}</dt>
        <dd>{usageNode}</dd>
        <dt className="text-faint">{t('apps.location')}</dt>
        <dd className="font-mono text-[11.5px] break-all text-muted">
          {app.install_dir ?? t('apps.unknownValue')}
        </dd>
      </dl>

      <div className="border-t border-border pt-3 space-y-3">
        {loading && !details ? (
          <div className="flex items-center gap-2 text-xs text-muted py-1">
            <Loader2 className="w-3.5 h-3.5 animate-spin text-brand" />
            <span>{t('apps.details.loading')}</span>
          </div>
        ) : error && !details ? (
          <div className="text-xs text-notrec">{error}</div>
        ) : details ? (
          <>
            {blind ? (
              <p className="text-xs text-muted rounded-[10px] border border-border bg-surface-2/50 px-3 py-2">
                {t('apps.details.cannotInspect')}
              </p>
            ) : null}
            {/* Trust & Scope */}
            <section className="space-y-1.5">
              <h4 className="text-[11px] font-semibold uppercase tracking-wide text-faint">
                {t('apps.details.trustHeading')}
              </h4>
              <div className="flex flex-wrap items-center gap-2">
                <SignatureBadge status={details.signature_status} signer={details.signature_signer} />
                <span className="inline-flex items-center gap-1 rounded-full border border-border bg-surface-2/50 px-2.5 py-0.5 text-[11.5px] text-muted">
                  {details.has_system_scope ? (
                    <Users className="w-3.5 h-3.5 shrink-0" />
                  ) : (
                    <UserCheck className="w-3.5 h-3.5 shrink-0" />
                  )}
                  {details.has_system_scope ? t('apps.details.scopeAllUsers') : t('apps.details.scopePerUser')}
                </span>
                {details.has_admin_service ? (
                  <span className="inline-flex items-center gap-1 rounded-full border border-review/35 bg-review/10 px-2.5 py-0.5 text-[11.5px] text-review">
                    <Cog className="w-3.5 h-3.5 shrink-0" />
                    {t('apps.details.hasAdminService')}
                  </span>
                ) : null}
              </div>
              {details.signature_status === 'unsigned' ? (
                <p className="text-[11.5px] text-muted">{t('apps.details.signatureUnsignedHint')}</p>
              ) : details.signature_status === 'invalid' ? (
                <p className="text-[11.5px] text-notrec">{t('apps.details.signatureInvalidHint')}</p>
              ) : details.signature_status === 'unknown' ? (
                <p className="text-[11.5px] text-muted">{t('apps.details.signatureUnknownHint')}</p>
              ) : null}
              {details.main_exe && !isStore && details.signature_status !== 'unknown' ? (
                <p className="text-[11px] text-faint break-all">
                  {t('apps.details.checkedFile', { file: details.main_exe })}
                </p>
              ) : null}
            </section>

            {/* Background Activity */}
            <section className="space-y-2">
              <h4 className="text-[11px] font-semibold uppercase tracking-wide text-faint">
                {t('apps.details.backgroundHeading')}
              </h4>
              <div className="space-y-1.5 text-xs">
                <div className="flex flex-wrap items-center gap-1.5">
                  <Activity
                    className={cn('w-3.5 h-3.5 shrink-0', details.running ? 'text-safe' : 'text-faint')}
                  />
                  <span className={details.running ? 'text-safe font-medium' : 'text-muted'}>
                    {t(`apps.details.${details.running ? 'runningNow' : blind ? 'cantTellRunning' : 'notRunning'}`)}
                  </span>
                  {details.running_processes.map((proc) => (
                    <span
                      key={proc}
                      className="font-mono text-[10.5px] px-1.5 py-0.5 rounded bg-safe/10 border border-safe/25 text-safe"
                    >
                      {proc}
                    </span>
                  ))}
                </div>

                <div className="flex flex-wrap items-start gap-1.5">
                  <Power className="w-3.5 h-3.5 shrink-0 mt-0.5 text-faint" />
                  {details.startup_items.length === 0 ? (
                    <span className="text-muted">{t(blind ? 'apps.details.cantTellStartup' : 'apps.details.noStartup')}</span>
                  ) : (
                    <div className="flex flex-wrap gap-1.5">
                      {details.startup_items.map((item) => (
                        <span
                          key={`${item.location}:${item.name}`}
                          className={cn(
                            'inline-flex items-center gap-1.5 px-2 py-0.5 rounded-full border text-[11px]',
                            item.enabled
                              ? 'border-review/35 bg-review/10 text-review'
                              : 'border-border bg-surface-2/50 text-faint'
                          )}
                        >
                          <span className="font-medium">{item.name}</span>
                          <span className="opacity-80">
                            · {t(`apps.details.startupLoc.${item.location}`)} ·{' '}
                            {item.enabled ? t('apps.details.enabled') : t('apps.details.disabled')}
                          </span>
                        </span>
                      ))}
                    </div>
                  )}
                </div>

                <div className="flex flex-wrap items-start gap-1.5">
                  <Cog className="w-3.5 h-3.5 shrink-0 mt-0.5 text-faint" />
                  {details.services.length === 0 ? (
                    <span className="text-muted">{t(blind ? 'apps.details.cantTellServices' : 'apps.details.noServices')}</span>
                  ) : (
                    <div className="space-y-1 flex-1 min-w-0">
                      {details.services.map((svc) => (
                        <div key={svc.name} className="flex flex-wrap items-center gap-1.5">
                          <span className="font-medium text-fg">{svc.display_name}</span>
                          <span className="px-1.5 py-0.5 rounded bg-surface-2/70 border border-border text-[10.5px] text-muted">
                            {t(`apps.details.startType.${svc.start_type}`)}
                          </span>
                          {svc.is_driver ? (
                            <span className="px-1.5 py-0.5 rounded bg-review/10 border border-review/30 text-[10.5px] text-review">
                              {t('apps.details.driverTag')}
                            </span>
                          ) : svc.runs_as_system ? (
                            <span className="px-1.5 py-0.5 rounded bg-review/10 border border-review/30 text-[10.5px] text-review">
                              {t('apps.details.systemTag')}
                            </span>
                          ) : null}
                        </div>
                      ))}
                    </div>
                  )}
                </div>
              </div>
            </section>

            {/* Permissions & Network Access */}
            <section className="space-y-2">
              <h4 className="text-[11px] font-semibold uppercase tracking-wide text-faint">
                {t('apps.details.permissionsHeading')}
              </h4>
              <div className="space-y-1.5 text-xs">
                {details.privacy_access.length === 0 ? (
                  <p className="text-muted">{t(blind ? 'apps.details.cantTellPrivacy' : 'apps.details.noPrivacyAccess')}</p>
                ) : (
                  <div className="flex flex-wrap gap-1.5">
                    {details.privacy_access.map((entry) => {
                      const Icon = capabilityIcon(entry.capability);
                      return (
                        <span
                          key={entry.capability}
                          className={cn(
                            'inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full border text-[11.5px]',
                            entry.in_use_now
                              ? 'border-notrec/40 bg-notrec/10 text-notrec font-medium'
                              : 'border-border bg-surface-2/60 text-fg'
                          )}
                        >
                          <Icon className="w-3.5 h-3.5 shrink-0" />
                          <span>{t(`apps.details.cap.${entry.capability}`)}</span>
                          <span className={entry.in_use_now ? 'text-notrec' : 'text-faint'}>
                            ·{' '}
                            {entry.in_use_now
                              ? t('apps.details.inUseNow')
                              : entry.last_used_ms
                                ? formatRelativeTime(entry.last_used_ms, language)
                                : t('apps.unknownValue')}
                          </span>
                        </span>
                      );
                    })}
                  </div>
                )}

                <div className="flex flex-wrap items-center gap-1.5 pt-0.5">
                  <Globe className="w-3.5 h-3.5 shrink-0 text-faint" />
                  {details.firewall.inbound_allow_count === 0 &&
                  details.firewall.outbound_allow_count === 0 ? (
                    <span className="text-muted">{t(blind ? 'apps.details.cantTellFirewall' : 'apps.details.noFirewallRules')}</span>
                  ) : (
                    <>
                      {details.firewall.inbound_allow_count > 0 ? (
                        <span className="px-2 py-0.5 rounded-full border border-review/35 bg-review/10 text-[11px] text-review font-medium">
                          {t('apps.details.firewallInbound', {
                            count: details.firewall.inbound_allow_count,
                          })}
                        </span>
                      ) : null}
                      {details.firewall.outbound_allow_count > 0 ? (
                        <span className="px-2 py-0.5 rounded-full border border-border bg-surface-2/60 text-[11px] text-muted">
                          {t('apps.details.firewallOutbound', {
                            count: details.firewall.outbound_allow_count,
                          })}
                        </span>
                      ) : null}
                    </>
                  )}
                </div>

                <p className="text-[11px] text-faint leading-relaxed pt-0.5">
                  {t('apps.details.windowsNote')}
                </p>
              </div>
            </section>
          </>
        ) : null}
      </div>

      {app.install_dir ? (
        <Button size="sm" variant="quiet" onClick={() => void openAppLocation(app.id, null).catch(() => {})}>
          <FolderOpen className="w-3.5 h-3.5" />
          {t('apps.openFolder')}
        </Button>
      ) : null}
    </div>
  );
}
