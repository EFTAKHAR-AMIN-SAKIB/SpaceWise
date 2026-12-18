import { CheckCheck, Loader2, ShieldCheck, Sparkles } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useSearchParams } from 'react-router-dom';
import { EmptyState } from '@/components/EmptyState';
import { GroupCard } from '@/components/GroupCard';
import { NoScanState } from '@/components/NoScanState';
import { Notice } from '@/components/Notice';
import { SAFETY_COLOR_VAR, SAFETY_ICONS } from '@/components/SafetyBadge';
import { Button } from '@/components/ui/Button';
import { getAllItems, getRuleGroups } from '@/lib/api';
import { formatBytes } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useScanStore } from '@/stores/scanStore';
import { useSelectionStore } from '@/stores/selectionStore';
import type { Item, RuleGroup, Safety } from '@/types/generated';

type SmartTab = Exclude<Safety, 'locked'>;

const TABS: SmartTab[] = ['safe', 'rebuildable', 'review', 'not_recommended'];

const toEntry = (item: Item) => ({
  id: item.id,
  name: item.name,
  path: item.path,
  sizeOnDisk: item.size_on_disk,
  safety: item.safety,
});

export function SmartClean() {
  const { t } = useTranslation();
  const [searchParams, setSearchParams] = useSearchParams();
  const tabParam = searchParams.get('tab') as SmartTab | null;
  const activeTab: SmartTab = tabParam && TABS.includes(tabParam) ? tabParam : 'safe';
  const [groups, setGroups] = useState<RuleGroup[] | null>(null);
  const [bulkBusy, setBulkBusy] = useState(false);

  const summary = useScanStore((s) => s.summary);
  const scanRevision = useScanStore((s) => s.scanRevision);
  const selectItems = useSelectionStore((s) => s.selectItems);

  useEffect(() => {
    if (!summary) {
      setGroups([]);
      return;
    }
    let cancelled = false;
    setGroups(null);
    void getRuleGroups(summary.scan_id, activeTab)
      .then((res) => {
        if (!cancelled) setGroups(res);
      })
      .catch(() => {
        if (!cancelled) setGroups([]);
      });
    return () => {
      cancelled = true;
    };
  }, [summary, scanRevision, activeTab]);

  if (!summary) return <NoScanState icon={<ShieldCheck className="w-6 h-6" />} />;

  const tabBytes: Record<SmartTab, number> = {
    safe: summary.by_safety.safe,
    rebuildable: summary.by_safety.rebuildable,
    review: summary.by_safety.review,
    not_recommended: summary.by_safety.not_recommended,
  };

  const runBulk = async (filter: Parameters<typeof getAllItems>[1]) => {
    setBulkBusy(true);
    try {
      const items = await getAllItems(summary.scan_id, filter);
      selectItems(items.map(toEntry));
    } finally {
      setBulkBusy(false);
    }
  };

  return (
    <div className="space-y-5">
      <div role="tablist" className="grid grid-cols-2 lg:grid-cols-4 gap-2.5">
        {TABS.map((id) => {
          const isActive = activeTab === id;
          const Icon = SAFETY_ICONS[id];
          const color = SAFETY_COLOR_VAR[id];
          return (
            <button
              key={id}
              role="tab"
              aria-selected={isActive}
              type="button"
              onClick={() => setSearchParams({ tab: id })}
              className={cn(
                'relative text-left rounded-card border px-4 py-3 transition-colors overflow-hidden',
                isActive ? 'bg-surface border-[var(--border-strong)]' : 'bg-transparent border-border hover:bg-surface'
              )}
            >
              <span
                className="absolute left-0 right-0 bottom-0 h-[3px] transition-opacity"
                style={{ backgroundColor: color, opacity: isActive ? 1 : 0 }}
              />
              <span className="flex items-center gap-1.5 text-xs font-semibold" style={{ color }}>
                <Icon className="w-3.5 h-3.5" strokeWidth={2.1} />
                {t(`smartClean.tabs.${id}`)}
              </span>
              <b className="block font-display text-[20px] font-semibold tabular-nums mt-0.5">
                {formatBytes(tabBytes[id])}
              </b>
            </button>
          );
        })}
      </div>

      <Notice
        tone={activeTab === 'not_recommended' ? 'danger' : activeTab === 'review' ? 'warn' : 'calm'}
        action={
          activeTab === 'safe' && groups && groups.length > 0 ? (
            <Button
              size="sm"
              variant="secondary"
              disabled={bulkBusy}
              onClick={() => void runBulk({ safety: 'safe' })}
            >
              {bulkBusy ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : <CheckCheck className="w-3.5 h-3.5" />}
              {t('smartClean.selectAllSafe', { size: formatBytes(summary.by_safety.safe) })}
            </Button>
          ) : activeTab === 'rebuildable' && groups && groups.length > 0 ? (
            <Button
              size="sm"
              variant="secondary"
              disabled={bulkBusy}
              onClick={() =>
                void runBulk({ category: 'DevArtifacts', safety: 'rebuildable', older_than_days: 90 })
              }
            >
              {bulkBusy ? <Loader2 className="w-3.5 h-3.5 animate-spin" /> : <CheckCheck className="w-3.5 h-3.5" />}
              {t('smartClean.selectInactiveBuild')}
            </Button>
          ) : null
        }
      >
        {t(`smartClean.helperText.${activeTab}`)}
      </Notice>

      {groups === null ? (
        <div className="space-y-2.5">
          {[0, 1, 2].map((n) => (
            <div key={n} className="h-[64px] rounded-card border border-border bg-surface/60 animate-pulse" />
          ))}
        </div>
      ) : groups.length === 0 ? (
        <EmptyState
          icon={<Sparkles className="w-6 h-6" />}
          title={t('smartClean.emptyTab')}
          description={t('smartClean.emptyTabDesc')}
        />
      ) : (
        <div className="space-y-2.5">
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
