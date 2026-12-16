import {
  AlertTriangle,
  Check,
  ChevronDown,
  ChevronRight,
  Code2,
  ExternalLink,
  Play,
  Shield,
  XCircle,
} from 'lucide-react';
import { Fragment, useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { EmptyState } from '@/components/EmptyState';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Checkbox } from '@/components/ui/Checkbox';
import { getProjects, openInExplorer } from '@/lib/api';
import { formatRelativeTime } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useScanStore } from '@/stores/scanStore';
import { useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';
import type { GitState, Project } from '@/types/generated';

const NINETY_DAYS_MS = 90 * 86_400_000;

function GitStatusBadge({ git }: { git: GitState }) {
  const { t } = useTranslation();
  const label = t(`projects.git.${git}`);
  const tip = t(`projects.gitTip.${git}`);

  if (git === 'synced') {
    return (
      <span
        title={tip}
        className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full text-[11.5px] font-semibold bg-safe/15 text-safe"
      >
        <Check className="w-3 h-3" /> {label}
      </span>
    );
  }
  if (git === 'uncommitted' || git === 'unpushed') {
    return (
      <span
        title={tip}
        className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full text-[11.5px] font-semibold bg-review/15 text-review"
      >
        <AlertTriangle className="w-3 h-3" /> {label}
      </span>
    );
  }
  return (
    <span
      title={tip}
      className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full text-[11.5px] font-semibold bg-notrec/15 text-[#FF8A8A]"
    >
      <XCircle className="w-3 h-3" /> {label}
    </span>
  );
}

export function DevProjects() {
  const { t } = useTranslation();
  const lang = useSettingsStore((s) => s.language);
  const sandboxMode = useSettingsStore((s) => s.sandboxMode);
  const summary = useScanStore((s) => s.summary);
  const scanRevision = useScanStore((s) => s.scanRevision);
  const startScan = useScanStore((s) => s.startScan);
  const startSandboxScan = useScanStore((s) => s.startSandboxScan);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const selectItems = useSelectionStore((s) => s.selectItems);
  const deselectItems = useSelectionStore((s) => s.deselectItems);

  const [projects, setProjects] = useState<Project[]>([]);
  const [loading, setLoading] = useState(false);
  const [filter, setFilter] = useState<'all' | 'inactive' | 'unsaved'>('all');
  const [expandedIds, setExpandedIds] = useState<Record<number, boolean>>({});

  useEffect(() => {
    if (!summary) {
      setProjects([]);
      return;
    }
    let cancelled = false;
    setLoading(true);
    void getProjects(summary.scan_id)
      .then((res) => {
        if (!cancelled) {
          setProjects(res);
          setLoading(false);
        }
      })
      .catch(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [summary, scanRevision]);

  if (!summary) {
    return (
      <EmptyState
        icon={<Code2 className="w-6 h-6" />}
        title={t('app.noScanTitle')}
        description={t('app.noScanDesc')}
        action={
          <div className="flex gap-2.5">
            <Button variant="primary" onClick={() => void startScan('full')}>
              <Play className="w-4 h-4" />
              {t('app.runFullScan')}
            </Button>
            {sandboxMode ? (
              <Button variant="secondary" onClick={() => void startSandboxScan()}>
                {t('app.scanSandboxBtn')}
              </Button>
            ) : null}
          </div>
        }
      />
    );
  }

  const now = Date.now();
  const filtered = projects.filter((p) => {
    if (filter === 'inactive') return p.last_activity > 0 && now - p.last_activity > NINETY_DAYS_MS;
    if (filter === 'unsaved') {
      return p.git === 'uncommitted' || p.git === 'unpushed' || p.git === 'no_remote' || p.git === 'not_git';
    }
    return true;
  });

  const isProjectSelected = (p: Project) =>
    p.artifacts.length > 0 && p.artifacts.every((a) => Boolean(selectedItems[a.item_id]));

  const toggleProjectArtifacts = (p: Project) => {
    if (p.artifacts.length === 0) return;
    if (isProjectSelected(p)) {
      deselectItems(p.artifacts.map((a) => a.item_id));
    } else {
      selectItems(
        p.artifacts.map((a) => ({
          id: a.item_id,
          name: `${p.name} · ${a.folder_name}`,
          path: a.path,
          sizeOnDisk: a.size_on_disk,
          safety: 'rebuildable',
        }))
      );
    }
  };

  return (
    <div className="space-y-4">
      <div className="flex items-center gap-2.5 px-4 py-3 rounded-[10px] bg-rebuildable/10 border border-rebuildable/30 text-[13px]">
        <Shield className="w-4 h-4 text-[#7FB0FF] shrink-0" />
        <span>{t('projects.banner')}</span>
      </div>

      <div className="flex flex-wrap gap-2 items-center">
        {(
          [
            ['all', 'projects.filterAll'],
            ['inactive', 'projects.filterInactive'],
            ['unsaved', 'projects.filterUnsaved'],
          ] as const
        ).map(([id, key]) => (
          <button
            key={id}
            type="button"
            onClick={() => setFilter(id)}
            className={cn(
              'px-3 py-1 rounded-full border text-xs transition-colors',
              filter === id
                ? 'border-brand text-brand bg-brand/10'
                : 'border-border text-muted hover:text-text'
            )}
          >
            {t(key)}
          </button>
        ))}
        {loading ? <span className="text-xs text-muted ml-auto">Checking git…</span> : null}
      </div>

      {!loading && filtered.length === 0 ? (
        <EmptyState
          icon={<Code2 className="w-6 h-6" />}
          title={t('projects.emptyTitle')}
          description={t('projects.emptyDesc')}
        />
      ) : (
        <Card className="p-0 overflow-hidden">
          <table className="w-full border-collapse text-[13px]">
            <thead>
              <tr className="border-b border-border text-xs text-muted">
                <th className="py-2.5 px-3 w-9" />
                <th className="py-2.5 px-3 text-left font-medium">{t('projects.colProject')}</th>
                <th className="py-2.5 px-3 text-left font-medium">{t('projects.colStack')}</th>
                <th className="py-2.5 px-3 text-left font-medium">{t('projects.colTotal')}</th>
                <th className="py-2.5 px-3 text-left font-medium">{t('projects.colRebuildable')}</th>
                <th className="py-2.5 px-3 text-left font-medium">{t('projects.colActivity')}</th>
                <th className="py-2.5 px-3 text-left font-medium">{t('projects.colBackup')}</th>
                <th className="py-2.5 px-3 text-left font-medium">{t('projects.colImpact')}</th>
                <th className="py-2.5 px-3 text-right font-medium" />
              </tr>
            </thead>
            <tbody className="divide-y divide-border">
              {filtered.map((p) => {
                const expanded = Boolean(expandedIds[p.id]);
                const isInactive = p.last_activity > 0 && Date.now() - p.last_activity >= NINETY_DAYS_MS;
                const impactBadge =
                  p.rebuildable === 0 ? (
                    <span className="text-xs text-muted">{t('projects.impactNone')}</span>
                  ) : isInactive ? (
                    <div title={t('projects.impactLowDesc')}>
                      <span className="inline-block px-2 py-0.5 rounded-full text-[11px] font-semibold bg-safe/15 text-safe">
                        {t('projects.impactLow')}
                      </span>
                      <div className="text-[11px] text-muted mt-0.5 max-w-[210px] leading-snug">
                        {t('projects.impactLowDesc')}
                      </div>
                    </div>
                  ) : (
                    <div title={t('projects.impactMedDesc')}>
                      <span className="inline-block px-2 py-0.5 rounded-full text-[11px] font-semibold bg-review/15 text-review">
                        {t('projects.impactMed')}
                      </span>
                      <div className="text-[11px] text-muted mt-0.5 max-w-[210px] leading-snug">
                        {t('projects.impactMedDesc')}
                      </div>
                    </div>
                  );
                return (
                  <Fragment key={p.id}>
                    <tr className="hover:bg-surface-2/40">
                      <td className="py-3 px-3">
                        <Checkbox
                          checked={isProjectSelected(p)}
                          locked={p.artifacts.length === 0}
                          ariaLabel={p.name}
                          onToggle={() => toggleProjectArtifacts(p)}
                        />
                      </td>
                      <td
                        className="py-3 px-3 cursor-pointer"
                        onClick={() =>
                          setExpandedIds((prev) => ({ ...prev, [p.id]: !prev[p.id] }))
                        }
                      >
                        <div className="flex items-center gap-1.5 font-semibold">
                          {expanded ? (
                            <ChevronDown className="w-3.5 h-3.5 text-muted" />
                          ) : (
                            <ChevronRight className="w-3.5 h-3.5 text-muted" />
                          )}
                          <span>{p.name}</span>
                        </div>
                        <div className="text-xs text-muted pl-5">{p.root}</div>
                      </td>
                      <td className="py-3 px-3">
                        {p.stacks.map((s) => (
                          <span
                            key={s}
                            className="inline-block px-2 py-0.5 rounded-md bg-surface-2 text-[11px] mr-1"
                          >
                            {s}
                          </span>
                        ))}
                      </td>
                      <td className="py-3 px-3">
                        <SizeText bytes={p.total} className="font-normal" />
                      </td>
                      <td className="py-3 px-3">
                        <SizeText bytes={p.rebuildable} className="text-[#7FB0FF]" />
                      </td>
                      <td className="py-3 px-3 text-muted">
                        {p.last_activity > 0 ? formatRelativeTime(p.last_activity, lang) : '—'}
                      </td>
                      <td className="py-3 px-3">
                        <GitStatusBadge git={p.git} />
                      </td>
                      <td className="py-3 px-3 align-top">{impactBadge}</td>
                      <td className="py-3 px-3 text-right">
                        <div className="inline-flex items-center gap-1.5">
                          <Button
                            size="sm"
                            variant="ghost"
                            onClick={() => void openInExplorer(summary.scan_id, p.id)}
                          >
                            <ExternalLink className="w-3.5 h-3.5" />
                          </Button>
                          <Button
                            size="sm"
                            disabled={p.artifacts.length === 0}
                            onClick={() => toggleProjectArtifacts(p)}
                          >
                            {t('projects.cleanBuildFiles')}
                          </Button>
                        </div>
                      </td>
                    </tr>
                    {expanded
                      ? p.artifacts.map((art) => (
                          <tr key={art.item_id} className="bg-black/15 text-xs">
                            <td />
                            <td colSpan={3} className="py-2 px-8 text-muted">
                              <b className="text-text">{art.folder_name}</b> · {art.path}
                            </td>
                            <td className="py-2 px-3">
                              <SizeText bytes={art.size_on_disk} className="text-[#7FB0FF]" />
                            </td>
                            <td colSpan={4} className="py-2 px-3 text-muted">
                              {formatRelativeTime(art.modified, lang)}
                            </td>
                          </tr>
                        ))
                      : null}
                  </Fragment>
                );
              })}
            </tbody>
          </table>
        </Card>
      )}
    </div>
  );
}
