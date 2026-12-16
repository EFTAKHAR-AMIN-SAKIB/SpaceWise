import { AlertTriangle, Check, ChevronDown, ChevronRight, Shield, XCircle } from 'lucide-react';
import { Fragment, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Checkbox } from '@/components/ui/Checkbox';
import { MOCK_PROJECTS } from '@/data/mockData';
import { formatRelativeTime } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';
import type { GitState, Project } from '@/types/models';

const NINETY_DAYS_MS = 90 * 86_400_000;

function GitStatusBadge({ git }: { git: GitState }) {
  const { t } = useTranslation();
  const label = t(`projects.git.${git}`);

  if (git === 'synced') {
    return (
      <span className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full text-[11.5px] font-semibold bg-safe/15 text-safe">
        <Check className="w-3 h-3" /> {label}
      </span>
    );
  }
  if (git === 'uncommitted' || git === 'unpushed') {
    return (
      <span className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full text-[11.5px] font-semibold bg-review/15 text-review">
        <AlertTriangle className="w-3 h-3" /> {label}
      </span>
    );
  }
  return (
    <span className="inline-flex items-center gap-1 px-2.5 py-0.5 rounded-full text-[11.5px] font-semibold bg-notrec/15 text-[#FF8A8A]">
      <XCircle className="w-3 h-3" /> {label}
    </span>
  );
}

export function DevProjects() {
  const { t } = useTranslation();
  const lang = useSettingsStore((s) => s.language);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const selectItems = useSelectionStore((s) => s.selectItems);
  const deselectItems = useSelectionStore((s) => s.deselectItems);

  const [filter, setFilter] = useState<'all' | 'inactive' | 'unsaved'>('all');
  const [expandedIds, setExpandedIds] = useState<Record<number, boolean>>({});

  const now = Date.now();
  const projects = MOCK_PROJECTS.filter((p) => {
    if (filter === 'inactive') return now - p.lastActivity > NINETY_DAYS_MS;
    if (filter === 'unsaved') return p.git === 'uncommitted' || p.git === 'unpushed' || p.git === 'no_remote';
    return true;
  });

  const isProjectSelected = (p: Project) =>
    p.artifacts.length > 0 && p.artifacts.every((a) => Boolean(selectedItems[a.itemId]));

  const toggleProjectArtifacts = (p: Project) => {
    if (isProjectSelected(p)) {
      deselectItems(p.artifacts.map((a) => a.itemId));
    } else {
      selectItems(
        p.artifacts.map((a) => ({
          id: a.itemId,
          name: `${p.name} · ${a.folderName}`,
          path: a.path,
          sizeOnDisk: a.sizeOnDisk,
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

      <div className="flex flex-wrap gap-2">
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
      </div>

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
              <th className="py-2.5 px-3 text-right font-medium" />
            </tr>
          </thead>
          <tbody className="divide-y divide-border">
            {projects.map((p) => {
              const expanded = Boolean(expandedIds[p.id]);
              return (
                <Fragment key={p.id}>
                  <tr className="hover:bg-surface-2/40">
                    <td className="py-3 px-3">
                      <Checkbox
                        checked={isProjectSelected(p)}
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
                      {formatRelativeTime(p.lastActivity, lang)}
                    </td>
                    <td className="py-3 px-3">
                      <GitStatusBadge git={p.git} />
                    </td>
                    <td className="py-3 px-3 text-right">
                      <Button size="sm" onClick={() => toggleProjectArtifacts(p)}>
                        {t('projects.cleanBuildFiles')}
                      </Button>
                    </td>
                  </tr>
                  {expanded
                    ? p.artifacts.map((art) => (
                        <tr key={art.itemId} className="bg-black/15 text-xs">
                          <td />
                          <td colSpan={3} className="py-2 px-8 text-muted">
                            <b className="text-text">{art.folderName}</b> · {art.path}
                          </td>
                          <td className="py-2 px-3">
                            <SizeText bytes={art.sizeOnDisk} className="text-[#7FB0FF]" />
                          </td>
                          <td colSpan={3} className="py-2 px-3 text-muted">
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
    </div>
  );
}
