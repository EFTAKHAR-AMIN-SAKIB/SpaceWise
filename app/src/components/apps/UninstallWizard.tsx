import { CheckCircle2, Loader2, Power, RefreshCw } from 'lucide-react';
import { useCallback, useEffect, useRef, useState } from 'react';
import { createPortal } from 'react-dom';
import { useTranslation } from 'react-i18next';
import { AppAvatar } from '@/components/apps/AppRow';
import { LeftoversStep } from '@/components/apps/LeftoversStep';
import { Notice } from '@/components/Notice';
import { SafetyBadge } from '@/components/SafetyBadge';
import { Button } from '@/components/ui/Button';
import { Modal } from '@/components/ui/Modal';
import { emptyRecycleBin } from '@/lib/api';
import {
  closeAppProcesses,
  deleteAppLeftovers,
  findAppLeftovers,
  getUninstallStatus,
  startUninstall,
} from '@/lib/appsApi';
import { formatBytes } from '@/lib/format';
import type { AppLeftover, InstalledApp, LeftoverCleanResult } from '@/types/generated';

type Step = 'confirm' | 'waiting' | 'scanning' | 'leftovers' | 'result';

const POLL_MS = 2000;

function errText(err: unknown): string {
  return err instanceof Error ? err.message : String(err);
}

interface UninstallWizardProps {
  app: InstalledApp;
  /** `changed` is true once the uninstaller was started (the list should be refreshed). */
  onClose: (changed: boolean) => void;
}

export function UninstallWizard({ app, onClose }: UninstallWizardProps) {
  const { t } = useTranslation();
  const [step, setStep] = useState<Step>('confirm');
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [closedApp, setClosedApp] = useState(false);
  const [understood, setUnderstood] = useState(false);
  const [typed, setTyped] = useState('');
  const [stillListed, setStillListed] = useState(false);
  const [leftovers, setLeftovers] = useState<AppLeftover[]>([]);
  const [result, setResult] = useState<LeftoverCleanResult | null>(null);
  const [binConfirm, setBinConfirm] = useState(false);
  const [binDone, setBinDone] = useState(false);
  const started = useRef(false);
  const scanningRef = useRef(false);
  const alive = useRef(true);

  useEffect(() => {
    alive.current = true;
    return () => {
      alive.current = false;
    };
  }, []);

  const notRec = app.safety === 'not_recommended';
  const runningNow = app.running && !closedApp;
  const canStart = !busy && !runningNow && (!notRec || (understood && typed.trim() === 'DELETE'));

  const scanLeftovers = useCallback(async () => {
    // The poller and "Check again" can both get here: look for leftovers only once.
    if (scanningRef.current) return;
    scanningRef.current = true;
    setStep('scanning');
    setError(null);
    try {
      const found = await findAppLeftovers(app.id);
      if (!alive.current) return;
      setLeftovers(found);
      setStep('leftovers');
    } catch (err) {
      scanningRef.current = false;
      if (!alive.current) return;
      setError(errText(err));
      setStep('waiting');
    }
  }, [app.id]);

  // `userAsked`: only an explicit "Check again" shows the "still installed" note.
  const checkStatus = useCallback(async (userAsked: boolean) => {
    try {
      const installed = await getUninstallStatus(app.id);
      if (!alive.current) return;
      if (!installed) await scanLeftovers();
      else if (userAsked) setStillListed(true);
    } catch (err) {
      if (alive.current) setError(errText(err));
    }
  }, [app.id, scanLeftovers]);

  // While the official uninstaller runs, watch for the app to disappear from Windows' list.
  useEffect(() => {
    if (step !== 'waiting') return;
    const timer = window.setInterval(() => {
      void getUninstallStatus(app.id)
        .then((installed) => {
          if (alive.current && !installed) void scanLeftovers();
        })
        .catch(() => {});
    }, POLL_MS);
    return () => window.clearInterval(timer);
  }, [step, app.id, scanLeftovers]);

  const handleCloseApp = async () => {
    setBusy(true);
    setError(null);
    try {
      await closeAppProcesses(app.id);
      if (alive.current) setClosedApp(true);
    } catch (err) {
      if (alive.current) setError(errText(err));
    } finally {
      if (alive.current) setBusy(false);
    }
  };

  const handleStart = async () => {
    if (!canStart) return;
    setBusy(true);
    setError(null);
    try {
      await startUninstall(app.id, notRec);
      started.current = true;
      if (!alive.current) return;
      setStep('waiting');
      // Demo apps (and already-removed apps) are gone immediately.
      await checkStatus(false);
    } catch (err) {
      if (alive.current) setError(errText(err));
    } finally {
      if (alive.current) setBusy(false);
    }
  };

  const handleDelete = async (ids: number[], overrideIds: number[]) => {
    setBusy(true);
    setError(null);
    try {
      const res = await deleteAppLeftovers(app.id, ids, overrideIds);
      if (!alive.current) return;
      setResult(res);
      setStep('result');
    } catch (err) {
      if (alive.current) setError(errText(err));
    } finally {
      if (alive.current) setBusy(false);
    }
  };

  const handleEmptyBin = async () => {
    setBusy(true);
    setError(null);
    try {
      await emptyRecycleBin();
      if (alive.current) setBinDone(true);
    } catch (err) {
      if (alive.current) setError(errText(err));
    } finally {
      if (alive.current) {
        setBusy(false);
        setBinConfirm(false);
      }
    }
  };

  const close = () => onClose(started.current);
  const dismissible = !busy && step !== 'scanning';

  const title =
    step === 'confirm'
      ? t('apps.wizard.confirmTitle', { name: app.name })
      : step === 'waiting'
        ? t('apps.wizard.waitingTitle')
        : step === 'result'
          ? t('apps.wizard.resultTitle')
          : t('apps.wizard.leftoversTitle', { name: app.name });

  // Portal: the page content sits in an animated (transformed) container, which would trap a
  // fixed-position dialog inside it.
  return createPortal(
    <Modal
      open
      onClose={dismissible ? close : undefined}
      dismissible={dismissible}
      tone={notRec && step === 'confirm' ? 'danger' : 'default'}
      className="w-[640px]"
      labelledBy="uninstall-title"
    >
      <div className="flex items-center gap-3">
        <AppAvatar id={app.id} name={app.name} size={40} />
        <div className="min-w-0 flex-1">
          <h2 id="uninstall-title" className="font-display text-[18px] font-semibold leading-snug">
            {title}
          </h2>
          <div className="text-xs text-muted truncate">
            {[app.publisher, app.version].filter(Boolean).join(' · ')}
            {app.size_source !== 'unknown' ? ` · ${formatBytes(app.size_bytes)}` : ''}
          </div>
        </div>
        <SafetyBadge
          safety={app.safety}
          labelOverride={app.kind === 'app' ? undefined : t(`apps.kind.${app.kind}`)}
        />
      </div>

      <div className="mt-4">
        {step === 'confirm' ? (
          <div className="space-y-3">
            <div className="p-4 rounded-[12px] bg-surface-2/60 border border-border text-[13px] space-y-2 leading-relaxed">
              <p className="text-muted">{t(`apps.explain.${app.kind}`)}</p>
              <p>
                <b>{t('apps.wizard.whatHappens')}</b>{' '}
                <span className="text-muted">{t('apps.wizard.whatHappensText', { name: app.name })}</span>
              </p>
              <p>
                <b>{t('apps.wizard.undo')}</b> <span className="text-muted">{t('apps.wizard.undoText')}</span>
              </p>
            </div>

            {runningNow ? (
              <Notice
                tone="warn"
                action={
                  <Button size="sm" variant="secondary" disabled={busy} onClick={() => void handleCloseApp()}>
                    {busy ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : <Power className="w-3.5 h-3.5" />}
                    {busy ? t('apps.wizard.closing') : t('apps.wizard.closeApp', { name: app.name })}
                  </Button>
                }
              >
                {t('apps.wizard.runningWarn', { name: app.name, processes: app.running_processes.join(', ') })}
              </Notice>
            ) : null}
            {closedApp ? <Notice tone="calm">{t('apps.wizard.closed', { name: app.name })}</Notice> : null}

            {notRec ? (
              <div className="rounded-[12px] border border-notrec/30 bg-notrec/[0.07] p-3 space-y-2">
                <label className="flex items-start gap-2 text-[13px] cursor-pointer">
                  <input
                    type="checkbox"
                    checked={understood}
                    onChange={(e) => setUnderstood(e.target.checked)}
                    className="mt-0.5 w-4 h-4"
                    style={{ accentColor: 'var(--notrec)' }}
                  />
                  <span>{t('apps.wizard.understand')}</span>
                </label>
                <label className="block text-xs text-muted" htmlFor="uninstall-type">
                  {t('apps.wizard.typeDelete')}
                </label>
                <input
                  id="uninstall-type"
                  type="text"
                  value={typed}
                  onChange={(e) => setTyped(e.target.value)}
                  placeholder="DELETE"
                  autoComplete="off"
                  spellCheck={false}
                  className="field w-full font-mono tracking-[0.08em]"
                />
              </div>
            ) : null}

            <div className="flex justify-end gap-2.5 pt-1">
              <Button variant="secondary" onClick={close} disabled={busy} autoFocus>
                {t('apps.wizard.cancel')}
              </Button>
              <Button variant={notRec ? 'danger' : 'primary'} disabled={!canStart} onClick={() => void handleStart()}>
                {busy && !runningNow ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : null}
                {busy && !runningNow ? t('apps.wizard.starting') : t('apps.wizard.start')}
              </Button>
            </div>
          </div>
        ) : null}

        {step === 'waiting' ? (
          <div className="space-y-3">
            <div className="flex items-start gap-3 p-4 rounded-[12px] border border-border bg-surface-2/50">
              <Loader2 className="w-5 h-5 text-brand animate-spin shrink-0 mt-0.5" />
              <div className="text-[13px] leading-relaxed">
                <p>{t('apps.wizard.waitingText', { name: app.name })}</p>
                <p className="text-xs text-muted mt-1.5">{t('apps.wizard.waitingHint')}</p>
              </div>
            </div>
            {stillListed ? <Notice tone="warn">{t('apps.wizard.stillInstalled', { name: app.name })}</Notice> : null}
            <div className="flex justify-end gap-2.5">
              <Button variant="secondary" onClick={close}>
                {t('apps.wizard.close')}
              </Button>
              <Button variant="primary" onClick={() => void checkStatus(true)}>
                <RefreshCw className="w-3.5 h-3.5" />
                {t('apps.wizard.checkAgain')}
              </Button>
            </div>
          </div>
        ) : null}

        {step === 'scanning' ? (
          <div className="flex items-center gap-3 py-8 justify-center text-[13px] text-muted">
            <Loader2 className="w-5 h-5 text-brand animate-spin" />
            {t('apps.wizard.scanning')}
          </div>
        ) : null}

        {step === 'leftovers' ? (
          <LeftoversStep app={app} leftovers={leftovers} busy={busy} onDelete={handleDelete} onKeep={close} />
        ) : null}

        {step === 'result' && result ? (
          <div className="space-y-3">
            <Notice tone="calm">
              {result.cleaned_count > 0
                ? t('apps.wizard.resultText', {
                    count: Number(result.cleaned_count),
                    size: formatBytes(Number(result.freed_bytes)),
                  })
                : t('apps.wizard.resultNone')}
            </Notice>
            {result.skipped_count > 0 ? (
              <div className="text-xs space-y-1">
                <div className="font-semibold">{t('apps.wizard.skipped', { count: Number(result.skipped_count) })}</div>
                {result.outcomes
                  .filter((o) => o.status !== 'cleaned')
                  .map((o) => (
                    <div key={o.id} className="text-muted break-all">
                      <span className="font-mono">{o.path}</span> — {o.reason}
                    </div>
                  ))}
              </div>
            ) : null}
            {result.cleaned_count > 0 ? (
              <div className="rounded-[12px] border border-border p-3 text-[13px] space-y-2">
                <p className="text-muted leading-relaxed">{t('apps.wizard.binHint')}</p>
                {binDone ? (
                  <p className="text-safe flex items-center gap-1.5">
                    <CheckCircle2 className="w-4 h-4" />
                    {t('apps.wizard.binEmptied')}
                  </p>
                ) : binConfirm ? (
                  <div className="space-y-2">
                    <p className="text-notrec text-xs">{t('apps.wizard.emptyBinConfirm')}</p>
                    <div className="flex gap-2">
                      <Button size="sm" variant="secondary" disabled={busy} onClick={() => setBinConfirm(false)}>
                        {t('apps.wizard.cancel')}
                      </Button>
                      <Button size="sm" variant="danger" disabled={busy} onClick={() => void handleEmptyBin()}>
                        {busy ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : null}
                        {t('apps.wizard.emptyBinYes')}
                      </Button>
                    </div>
                  </div>
                ) : (
                  <Button size="sm" variant="secondary" onClick={() => setBinConfirm(true)}>
                    {t('apps.wizard.emptyBin')}
                  </Button>
                )}
              </div>
            ) : null}
            <div className="flex justify-end">
              <Button variant="primary" onClick={close} disabled={busy}>
                {t('apps.wizard.done')}
              </Button>
            </div>
          </div>
        ) : null}

        {error ? <p className="text-xs text-notrec mt-3 break-words">{error}</p> : null}
      </div>
    </Modal>,
    document.body
  );
}
