import {
  AlertTriangle,
  Box,
  ChevronDown,
  ChevronRight,
  Database,
  Download,
  Globe,
  Info,
  Layers,
  MessageSquare,
  Package,
  Sparkles,
} from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Card } from '@/components/ui/Card';
import { Checkbox } from '@/components/ui/Checkbox';
import { formatRelativeTime, truncateMiddle } from '@/lib/format';
import { useSettingsStore } from '@/stores/settingsStore';
import { useSelectionStore } from '@/stores/selectionStore';
import { useUiStore } from '@/stores/uiStore';
import type { RuleGroup, ScanItem } from '@/types/models';

const GROUP_ICONS: Record<string, typeof Layers> = {
  layers: Layers,
  globe: Globe,
  sparkles: Sparkles,
  alert: AlertTriangle,
  package: Package,
  database: Database,
  download: Download,
  message: MessageSquare,
  box: Box,
};

interface GroupCardProps {
  group: RuleGroup;
  defaultExpanded?: boolean;
}

export function GroupCard({ group, defaultExpanded = false }: GroupCardProps) {
  const { t } = useTranslation();
  const lang = useSettingsStore((s) => s.language);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const confirmedOverrides = useSelectionStore((s) => s.confirmedOverrides);
  const toggleItem = useSelectionStore((s) => s.toggleItem);
  const toggleGroup = useSelectionStore((s) => s.toggleGroup);
  const openDrawer = useUiStore((s) => s.openDrawer);
  const openOverride = useUiStore((s) => s.openOverride);
  const [expanded, setExpanded] = useState(defaultExpanded);

  const Icon = GROUP_ICONS[group.icon] ?? Layers;
  const isNotRec = group.safety === 'not_recommended';
  const selectedCount = group.items.filter((i) => Boolean(selectedItems[i.id])).length;
  const allSelected = group.items.length > 0 && selectedCount === group.items.length;
  const someSelected = selectedCount > 0 && !allSelected;
  const hasAnyOverride = group.items.some(
    (i) => Boolean(selectedItems[i.id]) && Boolean(confirmedOverrides[i.id])
  );

  const handleGroupCheckbox = () => {
    if (isNotRec) {
      const unconfirmed = group.items.filter((i) => !confirmedOverrides[i.id]);
      if (unconfirmed.length > 0) {
        openOverride({
          title: group.title,
          impact: group.impact,
          undo: group.undo,
          runningApp: group.closeApps[0],
          cloudSynced: group.items.some((i) => i.flags.cloudSynced),
          items: group.items,
        });
        return;
      }
    }
    toggleGroup(group.items);
  };

  const handleItemToggle = (item: ScanItem) => {
    if (item.safety === 'not_recommended' && !confirmedOverrides[item.id] && !selectedItems[item.id]) {
      openOverride({
        title: item.name,
        impact: group.impact,
        undo: group.undo,
        runningApp: item.flags.appRunning ?? group.closeApps[0],
        cloudSynced: item.flags.cloudSynced,
        items: [item],
      });
      return;
    }
    toggleItem({
      id: item.id,
      name: item.name,
      path: item.path,
      sizeOnDisk: item.sizeOnDisk,
      safety: item.safety,
    });
  };

  const openGroupDrawer = () => {
    openDrawer({
      title: group.title,
      safety: group.safety,
      why: group.why,
      impact: group.impact,
      undo: group.undo,
      path: group.items[0]?.path ?? '',
      sizeOnDisk: group.totalOnDisk,
      command: group.command,
    });
  };

  return (
    <Card className="p-0 overflow-hidden mb-2.5">
      <div
        className="flex items-center gap-3 px-4 py-3.5 cursor-pointer hover:bg-surface-2/40 transition-colors"
        onClick={() => setExpanded((v) => !v)}
      >
        <Checkbox
          checked={allSelected}
          indeterminate={someSelected}
          danger={isNotRec}
          ariaLabel={group.title}
          onToggle={handleGroupCheckbox}
        />

        <div className="w-[34px] h-[34px] rounded-[9px] bg-surface-2 grid place-items-center shrink-0">
          <Icon className="w-[18px] h-[18px] text-muted" strokeWidth={1.75} />
        </div>

        <div className="flex-1 min-w-0">
          <div className="font-semibold text-sm truncate">{group.title}</div>
          <div className="text-xs text-muted truncate">{group.subtitle}</div>
        </div>

        {group.closeApps.length > 0 ? (
          <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-[11.5px] font-medium bg-review/10 text-review border border-review/35">
            {t('smartClean.closeAppFirst', { app: group.closeApps[0] })}
          </span>
        ) : null}

        {group.requiresAdmin ? (
          <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-[11.5px] font-medium bg-review/10 text-review border border-review/35">
            {t('smartClean.adminNeeded')}
          </span>
        ) : null}

        <SafetyBadge
          safety={group.safety}
          labelOverride={hasAnyOverride ? t('safety.overrideTag') : undefined}
        />

        <SizeText bytes={group.totalOnDisk} className="min-w-[78px] text-right text-sm" />

        <button
          type="button"
          onClick={(e) => {
            e.stopPropagation();
            openGroupDrawer();
          }}
          aria-label="Info"
          className="w-[26px] h-[26px] rounded-[7px] border border-border text-muted hover:text-text hover:border-muted/60 grid place-items-center shrink-0"
        >
          <Info className="w-3.5 h-3.5" strokeWidth={1.75} />
        </button>

        <span className="text-muted">
          {expanded ? <ChevronDown className="w-4 h-4" /> : <ChevronRight className="w-4 h-4" />}
        </span>
      </div>

      {expanded ? (
        <div className="border-t border-border bg-black/15">
          {group.items.map((item) => {
            const isChecked = Boolean(selectedItems[item.id]);
            const isOverride = isChecked && Boolean(confirmedOverrides[item.id]);
            return (
              <div
                key={item.id}
                className="flex items-center gap-3 px-4 py-2.5 pl-11 text-[13px] border-b border-border/60 last:border-b-0 hover:bg-surface-2/30"
              >
                <Checkbox
                  checked={isChecked}
                  danger={item.safety === 'not_recommended'}
                  ariaLabel={item.name}
                  onToggle={() => handleItemToggle(item)}
                />
                <span className="font-semibold truncate max-w-[260px]">{item.name}</span>
                <span className="flex-1 text-muted truncate text-xs" title={item.path}>
                  {truncateMiddle(item.path, 58)}
                </span>
                {item.flags.cloudSynced ? (
                  <span className="text-[11px] px-2 py-0.5 rounded-full bg-review/10 text-review">
                    OneDrive
                  </span>
                ) : null}
                {isOverride ? (
                  <span className="text-[11px] px-2 py-0.5 rounded-full bg-notrec/15 text-notrec font-semibold">
                    {t('safety.overrideTag')}
                  </span>
                ) : null}
                <span className="text-xs text-muted whitespace-nowrap">
                  {formatRelativeTime(item.modified, lang)}
                </span>
                <SizeText bytes={item.sizeOnDisk} className="min-w-[70px] text-right text-[13px]" />
                <button
                  type="button"
                  onClick={() =>
                    openDrawer({
                      title: item.name,
                      safety: item.safety,
                      why: group.why,
                      impact: group.impact,
                      undo: group.undo,
                      path: item.path,
                      sizeOnDisk: item.sizeOnDisk,
                      command: group.command,
                    })
                  }
                  aria-label="Item info"
                  className="w-[24px] h-[24px] rounded-[6px] border border-border text-muted hover:text-text grid place-items-center shrink-0"
                >
                  <Info className="w-3 h-3" strokeWidth={1.75} />
                </button>
              </div>
            );
          })}
        </div>
      ) : null}
    </Card>
  );
}
