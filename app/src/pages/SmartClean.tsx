import { Play, ShieldAlert, ShieldCheck } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useSearchParams } from 'react-router-dom';
import { EmptyState } from '@/components/EmptyState';
import { GroupCard } from '@/components/GroupCard';
import { Button } from '@/components/ui/Button';
import { getItems, getRuleGroups } from '@/lib/api';
import { formatBytes } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useScanStore } from '@/stores/scanStore';
import { useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';
import type { RuleGroup, Safety } from '@/types/generated';

type SmartTab = Exclude<Safety, 'locked'>;

const TAB_DEFS: { id: SmartTab; colorClass: string }[] = [
  { id: 'safe', colorClass: 'text-safe' },
  { id: 'rebuildable', colorClass: 'text-[#7FB0FF]' },
  { id: 'review', colorClass: 'text-review' },
  { id: 'not_recommended', colorClass: 'text-[#FF8A8A]' },
];

export function SmartClean() {
  const { t } = useTranslation();
  const [searchParams, setSearchParams] = useSearchParams();
  const tabParam = searchParams.get('tab') as SmartTab | null;
  const [activeTab, setActiveTab] = useState<SmartTab>(
    tabParam && TAB_DEFS.some((tb) => tb.id === tabParam) ? tabParam : 'safe'
  );
  const [groups, setGroups] = useState<RuleGroup[]>([]);

  const summary = useScanStore((s) => s.summary);
  const scanRevision = useScanStore((s) => s.scanRevision);
  const startScan = useScanStore((s) => s.startScan);
  const startSandboxScan = useScanStore((s) => s.startSandboxScan);
  const sandboxMode = useSettingsStore((s) => s.sandboxMode);
  const selectItems = useSelectionStore((s) => s.selectItems);

  useEffect(() => {
    if (tabParam && TAB_DEFS.some((tb) => tb.id === tabParam)) {
      setActiveTab(tabParam);
    }
  }, [tabParam]);

  useEffect(() => {
    if (!summary) {
      setGroups([]);
      return;
    }
    let cancelled = false;
    void getRuleGroups(summary.scan_id, activeTab)
      .then((res) => {
        if (!cancelled) setGroups(res);
      })
      .catch(() => {});
    return () => {
      cancelled = true;
    };
  }, [summary, scanRevision, activeTab]);

  if (!summary) {
    return (
      <EmptyState
        icon={<ShieldCheck className="w-6 h-6" />}
        title={t('app.noScanTitle')}
        description={t('app.noScanDesc')}
        action={
          <div className="flex flex-wrap gap-2.5">
            <Button variant="primary" onClick={() => void startScan('quick')}>
              <Play className="w-4 h-4" />
              {t('app.runQuickScan')}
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

  const getTabBytes = (id: SmartTab): number => {
    if (id === 'safe') return summary.by_safety.safe;
    if (id === 'rebuildable') return summary.by_safety.rebuildable;
    if (id === 'review') return summary.by_safety.review;
    return summary.by_safety.not_recommended;
  };

  const handleTabChange = (tab: SmartTab) => {
    setActiveTab(tab);
    setSearchParams({ tab });
  };

  const handleSelectAllSafe = async () => {
    const page = await getItems(
      summary.scan_id,
      {
        rule_id: null,
        category: null,
        safety: 'safe',
        min_size: null,
        older_than_days: null,
        path_prefix: null,
        search: null,
      },
      'size_desc',
      0,
      500
    );
    selectItems(
      page.items.map((item) => ({
        id: item.id,
        name: item.name,
        path: item.path,
        sizeOnDisk: item.size_on_disk,
        safety: item.safety,
      }))
    );
  };

  const handleSelectInactiveBuild = async () => {
    const page = await getItems(
      summary.scan_id,
      {
        rule_id: null,
        category: 'DevArtifacts',
        safety: 'rebuildable',
        min_size: null,
        older_than_days: 90,
        path_prefix: null,
        search: null,
      },
      'size_desc',
      0,
      500
    );
    selectItems(
      page.items.map((item) => ({
        id: item.id,
        name: item.name,
        path: item.path,
        sizeOnDisk: item.size_on_disk,
        safety: item.safety,
      }))
    );
  };

  return (
    <div>
      <div className="flex flex-wrap gap-2 mb-4">
        {TAB_DEFS.map((tab) => {
          const isActive = activeTab === tab.id;
          return (
            <button
              key={tab.id}
              type="button"
              onClick={() => handleTabChange(tab.id)}
              className={cn(
                'px-4 py-2.5 rounded-[10px] border bg-surface text-left min-w-[170px] transition-colors',
                tab.colorClass,
                isActive ? 'border-current' : 'border-border hover:border-muted/50'
              )}
            >
              <span className="block text-[11.5px] text-muted">
                {t(`smartClean.tabs.${tab.id}`)}
              </span>
              <b className="text-[17px] tabular-nums">{formatBytes(getTabBytes(tab.id))}</b>
            </button>
          );
        })}
      </div>

      <div className="flex flex-wrap items-center gap-3 mb-4">
        <p
          className={cn(
            'flex-1 text-sm',
            activeTab === 'not_recommended' ? 'text-[#FF8A8A]' : 'text-muted'
          )}
        >
          {t(`smartClean.helperText.${activeTab}`)}
        </p>

        {activeTab === 'safe' && groups.length > 0 ? (
          <Button variant="secondary" onClick={() => void handleSelectAllSafe()}>
            {t('smartClean.selectAllSafe', {
              size: formatBytes(summary.by_safety.safe),
            })}
          </Button>
        ) : null}

        {activeTab === 'rebuildable' && groups.length > 0 ? (
          <Button variant="secondary" onClick={() => void handleSelectInactiveBuild()}>
            {t('smartClean.selectInactiveBuild')}
          </Button>
        ) : null}
      </div>

      {groups.length === 0 ? (
        <EmptyState
          icon={<ShieldAlert className="w-6 h-6" />}
          title={t('smartClean.emptyTab')}
          description={t(`smartClean.helperText.${activeTab}`)}
        />
      ) : (
        <div>
          {groups.map((group, index) => (
            <GroupCard
              key={group.rule_id}
              scanId={summary.scan_id}
              group={group}
              defaultExpanded={index === 0}
            />
          ))}
        </div>
      )}
    </div>
  );
}
