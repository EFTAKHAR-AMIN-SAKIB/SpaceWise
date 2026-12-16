import { ShieldAlert } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useSearchParams } from 'react-router-dom';
import { EmptyState } from '@/components/EmptyState';
import { GroupCard } from '@/components/GroupCard';
import { Button } from '@/components/ui/Button';
import { MOCK_HERO_SUMMARY, MOCK_RULE_GROUPS } from '@/data/mockData';
import { formatBytes } from '@/lib/format';
import { cn } from '@/lib/utils';
import { useSelectionStore } from '@/stores/selectionStore';
import type { Safety } from '@/types/models';

type SmartTab = Exclude<Safety, 'locked'>;

const TABS: { id: SmartTab; bytes: number; colorClass: string }[] = [
  { id: 'safe', bytes: MOCK_HERO_SUMMARY.safeBytes, colorClass: 'text-safe' },
  { id: 'rebuildable', bytes: MOCK_HERO_SUMMARY.rebuildableBytes, colorClass: 'text-[#7FB0FF]' },
  { id: 'review', bytes: MOCK_HERO_SUMMARY.reviewBytes, colorClass: 'text-review' },
  { id: 'not_recommended', bytes: MOCK_HERO_SUMMARY.notRecBytes, colorClass: 'text-[#FF8A8A]' },
];

export function SmartClean() {
  const { t } = useTranslation();
  const [searchParams, setSearchParams] = useSearchParams();
  const tabParam = searchParams.get('tab') as SmartTab | null;
  const [activeTab, setActiveTab] = useState<SmartTab>(
    tabParam && TABS.some((tb) => tb.id === tabParam) ? tabParam : 'safe'
  );

  const selectItems = useSelectionStore((s) => s.selectItems);

  useEffect(() => {
    if (tabParam && TABS.some((tb) => tb.id === tabParam)) {
      setActiveTab(tabParam);
    }
  }, [tabParam]);

  const handleTabChange = (tab: SmartTab) => {
    setActiveTab(tab);
    setSearchParams({ tab });
  };

  const groups = MOCK_RULE_GROUPS.filter((g) => g.safety === activeTab);

  const handleSelectAllSafe = () => {
    const safeItems = MOCK_RULE_GROUPS.filter((g) => g.safety === 'safe').flatMap((g) =>
      g.items.map((item) => ({
        id: item.id,
        name: item.name,
        path: item.path,
        sizeOnDisk: item.sizeOnDisk,
        safety: item.safety,
      }))
    );
    selectItems(safeItems);
  };

  const handleSelectInactiveBuild = () => {
    const ninetyDaysAgo = Date.now() - 90 * 86_400_000;
    const inactiveItems = MOCK_RULE_GROUPS.filter((g) => g.safety === 'rebuildable')
      .flatMap((g) => g.items)
      .filter((item) => item.modified < ninetyDaysAgo)
      .map((item) => ({
        id: item.id,
        name: item.name,
        path: item.path,
        sizeOnDisk: item.sizeOnDisk,
        safety: item.safety,
      }));
    selectItems(inactiveItems);
  };

  return (
    <div>
      <div className="flex flex-wrap gap-2 mb-4">
        {TABS.map((tab) => {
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
              <b className="text-[17px] tabular-nums">{formatBytes(tab.bytes)}</b>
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

        {activeTab === 'safe' ? (
          <Button variant="secondary" onClick={handleSelectAllSafe}>
            {t('smartClean.selectAllSafe', {
              size: formatBytes(MOCK_HERO_SUMMARY.safeBytes),
            })}
          </Button>
        ) : null}

        {activeTab === 'rebuildable' ? (
          <Button variant="secondary" onClick={handleSelectInactiveBuild}>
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
            <GroupCard key={group.ruleId} group={group} defaultExpanded={index === 0} />
          ))}
        </div>
      )}
    </div>
  );
}
