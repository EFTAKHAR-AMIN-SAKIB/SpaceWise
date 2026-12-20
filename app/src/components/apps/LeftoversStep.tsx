import { AlertTriangle, FolderOpen, Loader2, Lock } from 'lucide-react';
import { useMemo, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { Notice } from '@/components/Notice';
import { SafetyBadge } from '@/components/SafetyBadge';
import { Button } from '@/components/ui/Button';
import { Checkbox } from '@/components/ui/Checkbox';
import { openAppLocation } from '@/lib/appsApi';
import { formatBytes, truncateMiddle } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useSettingsStore } from '@/stores/settingsStore';
import type { AppLeftover, InstalledApp } from '@/types/generated';

const CONFIDENCE_STYLE: Record<AppLeftover['confidence'], string> = {
  high: 'text-safe border-safe/30 bg-safe/10',
  medium: 'text-rebuildable border-rebuildable/30 bg-rebuildable/10',
  low: 'text-review border-review/30 bg-review/10',
};

interface LeftoversStepProps {
  app: InstalledApp;
  leftovers: AppLeftover[];
  busy: boolean;
  onDelete: (ids: number[], overrideIds: number[]) => void;
  onKeep: () => void;
}

function LeftoverLine({
  item,
  appId,
  checked,
  onToggle,
}: {
  item: AppLeftover;
  appId: string;
  checked: boolean;
  onToggle?: () => void;
}) {
  const { t } = useTranslation();
  const locked = item.safety === 'locked';
  return (
    <div
      className={cn(
        'flex items-start gap-2.5 py-2.5 px-2 rounded-[10px]',
        !locked && 'cursor-pointer hover:bg-surface-2/60'
      )}
      onClick={locked ? undefined : onToggle}
    >
      <div className="pt-0.5">
        <Checkbox
          checked={checked}
          locked={locked}
          danger={item.safety === 'not_recommended'}
          ariaLabel={item.path}
          title={item.lock_reason ?? undefined}
          onToggle={onToggle}
        />
      </div>
      <div className="flex-1 min-w-0">
        <div className="flex items-center gap-1.5 flex-wrap">
          <span className="text-[13px] font-medium">{t(`apps.leftoverKind.${item.kind}`)}</span>
          {!locked ? (
            <span
              className={cn('px-1.5 rounded-full border text-[10.5px] font-semibold', CONFIDENCE_STYLE[item.confidence])}
              title={item.confidence === 'low' ? t('apps.wizard.lowHint') : undefined}
            >
              {t(`apps.wizard.confidence.${item.confidence}`)}
            </span>
          ) : null}
          {item.safety === 'not_recommended' ? <SafetyBadge safety="not_recommended" /> : null}
          {item.all_users ? (
            <span
              className="px-1.5 rounded-full border border-notrec/30 bg-notrec/10 text-notrec text-[10.5px] font-semibold"
              title={t('apps.wizard.allUsersTip')}
            >
              {t('apps.wizard.allUsers')}
            </span>
          ) : null}
          {item.in_use ? (
            <span className="px-1.5 rounded-full border border-review/30 bg-review/10 text-review text-[10.5px] font-semibold">
              {t('apps.wizard.inUse')}
            </span>
          ) : null}
        </div>
        <div className="font-mono text-[11.5px] text-muted mt-0.5 break-all" title={item.path}>
          {truncateMiddle(item.path, 78)}
        </div>
        {item.confidence === 'low' && !locked ? (
          <div className="text-[11.5px] text-review mt-0.5">{t('apps.wizard.lowHint')}</div>
        ) : null}
      </div>
      <span className="tabular-nums text-[13px] font-semibold min-w-[64px] text-right pt-0.5">
        {formatBytes(item.size_bytes)}
      </span>
      <Button
        size="sm"
        variant="ghost"
        className="h-7 px-2"
        title={t('apps.wizard.open')}
        aria-label={t('apps.wizard.open')}
        onClick={(e) => {
          e.stopPropagation();
          void openAppLocation(appId, item.id).catch(() => {});
        }}
      >
        <FolderOpen className="w-3.5 h-3.5" />
      </Button>
    </div>
  );
}

export function LeftoversStep({ app, leftovers, busy, onDelete, onKeep }: LeftoversStepProps) {
  const { t } = useTranslation();
  const [selected, setSelected] = useState<Set<number>>(() => new Set());
  const [understood, setUnderstood] = useState(false);
  const [typed, setTyped] = useState('');
  const isAdmin = useSettingsStore((s) => s.isAdmin);
  const sandboxMode = useSettingsStore((s) => s.sandboxMode);

  const removable = useMemo(() => leftovers.filter((l) => l.safety !== 'locked'), [leftovers]);
  const locked = useMemo(() => leftovers.filter((l) => l.safety === 'locked'), [leftovers]);
  const picked = removable.filter((l) => selected.has(l.id));
  const pickedSize = picked.reduce((s, l) => s + l.size_bytes, 0);
  const pickedNotRec = picked.filter((l) => l.safety === 'not_recommended');
  const pickedAllUsers = pickedNotRec.some((l) => l.all_users);
  const overrideOk = pickedNotRec.length === 0 || (understood && typed.trim() === 'DELETE');

  const toggle = (id: number) =>
    setSelected((prev) => {
      const next = new Set(prev);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });

  const selectLikely = () =>
    setSelected(
      new Set(
        removable.filter((l) => l.confidence === 'high' && l.safety === 'review' && !l.in_use).map((l) => l.id)
      )
    );

  if (leftovers.length === 0) {
    return (
      <div className="space-y-4">
        <Notice tone="calm">{t('apps.wizard.noLeftovers', { name: app.name })}</Notice>
        <div className="flex justify-end">
          <Button variant="primary" onClick={onKeep}>
            {t('apps.wizard.done')}
          </Button>
        </div>
      </div>
    );
  }

  return (
    <div className="space-y-3">
      <p className="text-[13px] text-muted leading-relaxed">{t('apps.wizard.leftoversIntro')}</p>

      {removable.length > 0 ? (
        <>
          <div className="flex items-center gap-2">
            <Button size="sm" variant="quiet" onClick={selectLikely} disabled={busy}>
              {t('apps.wizard.selectLikely')}
            </Button>
            {selected.size > 0 ? (
              <Button size="sm" variant="ghost" onClick={() => setSelected(new Set())} disabled={busy}>
                {t('apps.wizard.clearSelection')}
              </Button>
            ) : null}
          </div>
          <div className="rounded-[12px] border border-border divide-y divide-border px-1">
            {removable.map((item) => (
              <LeftoverLine
                key={item.id}
                item={item}
                appId={app.id}
                checked={selected.has(item.id)}
                onToggle={busy ? undefined : () => toggle(item.id)}
              />
            ))}
          </div>
        </>
      ) : null}

      {locked.length > 0 ? (
        <div className="rounded-[12px] border border-dashed border-border p-3">
          <div className="flex items-center gap-1.5 text-[13px] font-semibold">
            <Lock className="w-3.5 h-3.5 text-locked" />
            {t('apps.wizard.lockedTitle')}
          </div>
          <p className="text-xs text-muted mt-1 mb-1.5 leading-relaxed">{t('apps.wizard.lockedHint')}</p>
          <div className="divide-y divide-border">
            {locked.map((item) => (
              <LeftoverLine key={item.id} item={item} appId={app.id} checked={false} />
            ))}
          </div>
        </div>
      ) : null}

      {pickedNotRec.length > 0 ? (
        <div className="rounded-[12px] border border-notrec/30 bg-notrec/[0.07] p-3 space-y-2">
          <p className="text-xs text-notrec flex items-center gap-1.5">
            <AlertTriangle className="w-3.5 h-3.5 shrink-0" />
            {t('apps.wizard.notRecWarn')}
          </p>
          {pickedAllUsers ? (
            <p className="text-xs text-notrec leading-relaxed">{t('apps.wizard.allUsersWarn')}</p>
          ) : null}
          {pickedAllUsers && !isAdmin && !sandboxMode ? (
            <p className="text-xs text-muted leading-relaxed">{t('apps.wizard.allUsersAdmin')}</p>
          ) : null}
          <label className="flex items-start gap-2 text-[13px] cursor-pointer">
            <input
              type="checkbox"
              checked={understood}
              onChange={(e) => setUnderstood(e.target.checked)}
              className="mt-0.5 w-4 h-4"
              style={{ accentColor: 'var(--notrec)' }}
            />
            <span>{t('override.understandCheckbox')}</span>
          </label>
          <input
            type="text"
            value={typed}
            onChange={(e) => setTyped(e.target.value)}
            placeholder="DELETE"
            aria-label={t('override.typeDelete')}
            autoComplete="off"
            spellCheck={false}
            className="field w-full font-mono tracking-[0.08em]"
          />
        </div>
      ) : null}

      <div className="flex justify-end gap-2.5 pt-1">
        <Button variant="secondary" onClick={onKeep} disabled={busy}>
          {t('apps.wizard.keepAll')}
        </Button>
        <Button
          variant="primary"
          disabled={busy || picked.length === 0 || !overrideOk}
          onClick={() => onDelete(picked.map((l) => l.id), pickedNotRec.map((l) => l.id))}
        >
          {busy ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : null}
          {busy
            ? t('apps.wizard.deleting')
            : t('apps.wizard.deleteBtn', { count: picked.length, size: formatBytes(pickedSize) })}
        </Button>
      </div>
    </div>
  );
}
