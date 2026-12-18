import { useVirtualizer } from '@tanstack/react-virtual';
import { ChevronRight, Cloud, ExternalLink, Info } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { SAFETY_COLOR_VAR, SAFETY_ICONS, SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Checkbox } from '@/components/ui/Checkbox';
import { localizeRuleGroup } from '@/i18n/ruleStrings';
import { EMPTY_FILTER, closeApp, getItems, isAutoClosableApp, openInExplorer } from '@/lib/api';
import { formatCount, formatRelativeTime, truncateMiddle } from '@/lib/format';
import { cn } from '@/lib/utils';
import { toScanItem } from '@/hooks/useItemSelect';
import { useScanStore } from '@/stores/scanStore';
import { useSelectionStore } from '@/stores/selectionStore';
import { useSettingsStore } from '@/stores/settingsStore';
import { useUiStore } from '@/stores/uiStore';
import type { Item, RuleGroup } from '@/types/generated';

interface GroupCardProps {
  scanId: string;
  group: RuleGroup;
  defaultExpanded?: boolean;
}

const PAGE_SIZE = 200;

export function GroupCard({ scanId, group, defaultExpanded = false }: GroupCardProps) {
  const { t } = useTranslation();
  const lang = useSettingsStore((s) => s.language);
  const localizedGroup = localizeRuleGroup(group, lang);
  const scanRevision = useScanStore((s) => s.scanRevision);
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const confirmedOverrides = useSelectionStore((s) => s.confirmedOverrides);
  const toggleItem = useSelectionStore((s) => s.toggleItem);
  const selectItems = useSelectionStore((s) => s.selectItems);
  const deselectItems = useSelectionStore((s) => s.deselectItems);
  const openDrawer = useUiStore((s) => s.openDrawer);
  const openOverride = useUiStore((s) => s.openOverride);
  const openActionConfirm = useUiStore((s) => s.openActionConfirm);

  const [expanded, setExpanded] = useState(defaultExpanded);
  const [items, setItems] = useState<Item[] | null>(null);
  const [total, setTotal] = useState<number>(group.item_count);
  const [page, setPage] = useState(0);
  const [loading, setLoading] = useState(false);

  const scrollRef = useRef<HTMLDivElement>(null);

  const fetchPage = async (targetPage: number, append: boolean): Promise<Item[]> => {
    setLoading(true);
    try {
      const res = await getItems(
        scanId,
        { ...EMPTY_FILTER, rule_id: group.rule_id },
        'size_desc',
        targetPage,
        PAGE_SIZE
      );
      setTotal(res.total);
      setPage(targetPage);
      let nextList: Item[] = res.items;
      setItems((prev) => {
        nextList = append && prev ? [...prev, ...res.items] : res.items;
        return nextList;
      });
      return nextList;
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    setItems(null);
    setPage(0);
    setTotal(group.item_count);
  }, [scanId, scanRevision, group.rule_id, group.item_count]);

  useEffect(() => {
    if (expanded && items === null) {
      void fetchPage(0, false);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [expanded, items]);

  const loadedList = items ?? [];
  const rowVirtualizer = useVirtualizer({
    count: loadedList.length,
    getScrollElement: () => scrollRef.current,
    estimateSize: () => 44,
    overscan: 8,
  });

  const isNotRec = group.safety === 'not_recommended';
  const GroupIcon = SAFETY_ICONS[group.safety];
  const selectedCount = loadedList.filter((i) => Boolean(selectedItems[i.id])).length;
  const allSelected = loadedList.length > 0 && selectedCount === loadedList.length;
  const someSelected = selectedCount > 0 && !allSelected;
  const hasAnyOverride = loadedList.some(
    (i) => Boolean(selectedItems[i.id]) && Boolean(confirmedOverrides[i.id])
  );

  const handleGroupCheckbox = async () => {
    const list = items !== null ? items : await fetchPage(0, false);
    if (list.length === 0) return;

    if (isNotRec) {
      const unconfirmed = list.filter((i) => !confirmedOverrides[i.id]);
      if (unconfirmed.length > 0) {
        openOverride({
          title: localizedGroup.title,
          impact: localizedGroup.impact,
          undo: localizedGroup.undo,
          runningApp: localizedGroup.close_apps[0],
          cloudSynced: list.some((i) => i.flags.cloud_synced),
          items: list.map(toScanItem),
        });
        return;
      }
    }

    const currentlyAll = list.every((i) => Boolean(selectedItems[i.id]));
    if (currentlyAll) {
      deselectItems(list.map((i) => i.id));
    } else {
      selectItems(
        list.map((i) => ({
          id: i.id,
          name: i.name,
          path: i.path,
          sizeOnDisk: i.size_on_disk,
          safety: i.safety,
        }))
      );
    }
  };

  const handleItemToggle = (item: Item) => {
    if (
      item.safety === 'not_recommended' &&
      !confirmedOverrides[item.id] &&
      !selectedItems[item.id]
    ) {
      openOverride({
        title: item.name,
        impact: localizedGroup.impact,
        undo: localizedGroup.undo,
        runningApp: item.flags.app_running ?? localizedGroup.close_apps[0],
        cloudSynced: item.flags.cloud_synced,
        items: [toScanItem(item)],
      });
      return;
    }
    toggleItem({
      id: item.id,
      name: item.name,
      path: item.path,
      sizeOnDisk: item.size_on_disk,
      safety: item.safety,
    });
  };

  const openItemInfo = (item: Item) => {
    openDrawer({
      title: item.name,
      safety: item.safety,
      why: localizedGroup.why,
      impact: localizedGroup.impact,
      undo: localizedGroup.undo,
      path: item.path,
      sizeOnDisk: item.size_on_disk,
      command: localizedGroup.command ?? undefined,
      scanId,
      itemId: item.id,
    });
  };

  return (
    <Card className="p-0 overflow-hidden">
      <div
        role="button"
        tabIndex={0}
        aria-expanded={expanded}
        className="flex items-center gap-3 px-4 py-3.5 cursor-pointer hover:bg-surface-2/50 transition-colors"
        onClick={() => setExpanded((v) => !v)}
        onKeyDown={(e) => {
          if (e.target !== e.currentTarget) return;
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            setExpanded((v) => !v);
          }
        }}
      >
        <Checkbox
          checked={allSelected}
          indeterminate={someSelected}
          danger={isNotRec}
          ariaLabel={localizedGroup.title}
          onToggle={() => void handleGroupCheckbox()}
        />

        <div
          className="w-[34px] h-[34px] rounded-[10px] grid place-items-center shrink-0"
          style={{
            backgroundColor: `color-mix(in srgb, ${SAFETY_COLOR_VAR[group.safety]} 13%, transparent)`,
            color: SAFETY_COLOR_VAR[group.safety],
          }}
        >
          <GroupIcon className="w-[17px] h-[17px]" strokeWidth={1.9} />
        </div>

        <div className="flex-1 min-w-0">
          <div className="font-semibold text-sm truncate">{localizedGroup.title}</div>
          <div className="text-xs text-muted truncate">
            {t('smartClean.itemsCount', { formattedCount: formatCount(localizedGroup.item_count, lang) })} · {localizedGroup.why}
          </div>
        </div>

        {group.close_apps.length > 0 ? (
          isAutoClosableApp(group.close_apps[0]) ? (
            <button
              type="button"
              onClick={(e) => {
                e.stopPropagation();
                const targetApp = group.close_apps[0];
                openActionConfirm({
                  title: t('reviewModal.closeAppConfirmTitle', { app: targetApp }),
                  description: t('reviewModal.closeAppConfirmDesc', { app: targetApp }),
                  detail: t('reviewModal.closeAppConfirmDetail', { app: targetApp }),
                  confirmLabel: t('reviewModal.closeAppBtn', { app: targetApp }),
                  onConfirm: async () => {
                    await closeApp(targetApp);
                  },
                });
              }}
              className="inline-flex items-center px-2.5 py-0.5 rounded-full text-[11px] font-semibold bg-review/12 text-review border border-review/35 hover:bg-review/20 transition-colors"
            >
              {t('smartClean.closeAppFirst', { app: group.close_apps[0] })}
            </button>
          ) : (
            <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-[11px] font-semibold bg-review/10 text-review border border-review/30">
              {t('smartClean.closeAppFirst', { app: group.close_apps[0] })}
            </span>
          )
        ) : null}

        {group.requires_admin ? (
          <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-[11px] font-semibold bg-review/10 text-review border border-review/30">
            {t('smartClean.adminNeeded')}
          </span>
        ) : null}

        <SafetyBadge
          safety={group.safety}
          labelOverride={hasAnyOverride ? t('safety.overrideTag') : undefined}
        />

        <SizeText bytes={group.total_on_disk} className="min-w-[78px] text-right text-sm" />

        <button
          type="button"
          onClick={(e) => {
            e.stopPropagation();
            openDrawer({
              title: localizedGroup.title,
              safety: localizedGroup.safety,
              why: localizedGroup.why,
              impact: localizedGroup.impact,
              undo: localizedGroup.undo,
              path: loadedList[0]?.path ?? '',
              sizeOnDisk: localizedGroup.total_on_disk,
              command: localizedGroup.command ?? undefined,
              scanId,
              itemId: loadedList[0]?.id,
            });
          }}
          aria-label={t('smartClean.moreInfo')}
          title={t('smartClean.moreInfo')}
          className="icon-btn"
        >
          <Info className="w-3.5 h-3.5" strokeWidth={1.75} />
        </button>

        <ChevronRight
          className={cn('w-4 h-4 text-muted shrink-0 transition-transform duration-200', expanded && 'rotate-90')}
        />
      </div>

      {expanded ? (
        <div className="border-t border-border bg-bg/50">
          {loading && loadedList.length === 0 ? (
            <div className="px-4 py-3 text-xs text-muted">{t('app.loading')}</div>
          ) : (
            <div ref={scrollRef} className="max-h-[380px] overflow-y-auto">
              <div
                style={{
                  height: `${rowVirtualizer.getTotalSize()}px`,
                  position: 'relative',
                }}
              >
                {rowVirtualizer.getVirtualItems().map((virtualRow) => {
                  const item = loadedList[virtualRow.index];
                  if (!item) return null;
                  const isChecked = Boolean(selectedItems[item.id]);
                  const isOverride = isChecked && Boolean(confirmedOverrides[item.id]);

                  return (
                    <div
                      key={item.id}
                      tabIndex={0}
                      onKeyDown={(e) => {
                        if (e.key === ' ') {
                          e.preventDefault();
                          handleItemToggle(item);
                        } else if (e.key === 'Enter') {
                          e.preventDefault();
                          openItemInfo(item);
                        }
                      }}
                      style={{
                        position: 'absolute',
                        top: 0,
                        left: 0,
                        width: '100%',
                        height: `${virtualRow.size}px`,
                        transform: `translateY(${virtualRow.start}px)`,
                      }}
                      className="flex items-center gap-3 px-4 pl-11 text-[13px] border-b border-border/60 hover:bg-surface-2/50 focus:bg-surface-2/60 outline-none"
                    >
                      <Checkbox
                        checked={isChecked}
                        danger={item.safety === 'not_recommended'}
                        ariaLabel={item.name}
                        onToggle={() => handleItemToggle(item)}
                      />
                      <span className="font-medium truncate max-w-[240px]" title={item.name}>{item.name}</span>
                      <span className="flex-1 text-muted truncate text-xs" title={item.path}>
                        {truncateMiddle(item.path, 56)}
                      </span>
                      {item.flags.cloud_synced ? (
                        <span
                          title={t('smartClean.oneDriveSynced')}
                          className="inline-flex items-center gap-1 text-[11px] px-2 py-0.5 rounded-full bg-review/10 text-review"
                        >
                          <Cloud className="w-3 h-3" />
                          {t('smartClean.cloudTag')}
                        </span>
                      ) : null}
                      {isOverride ? (
                        <span className="text-[11px] px-2 py-0.5 rounded-full bg-notrec/12 text-notrec font-semibold">
                          {t('safety.overrideTag')}
                        </span>
                      ) : null}
                      <span className="text-xs text-muted whitespace-nowrap">
                        {formatRelativeTime(item.modified, lang)}
                      </span>
                      <SizeText
                        bytes={item.size_on_disk}
                        className="min-w-[70px] text-right text-[13px]"
                      />
                      <button
                        type="button"
                        onClick={() => void openInExplorer(scanId, item.id)}
                        aria-label={t('explorer.openInExplorer')}
                        title={t('explorer.openInExplorer')}
                        className="icon-btn w-6 h-6"
                      >
                        <ExternalLink className="w-3 h-3" strokeWidth={1.75} />
                      </button>
                      <button
                        type="button"
                        onClick={() => openItemInfo(item)}
                        aria-label={t('smartClean.moreInfo')}
                        title={t('smartClean.moreInfo')}
                        className="icon-btn w-6 h-6"
                      >
                        <Info className="w-3 h-3" strokeWidth={1.75} />
                      </button>
                    </div>
                  );
                })}
              </div>
            </div>
          )}

          {loadedList.length < total ? (
            <div className="px-4 py-2 border-t border-border/60 flex justify-center">
              <Button
                size="sm"
                variant="ghost"
                disabled={loading}
                onClick={() => void fetchPage(page + 1, true)}
              >
                {t('app.loadMore')} ({loadedList.length} / {total})
              </Button>
            </div>
          ) : null}
        </div>
      ) : null}
    </Card>
  );
}
