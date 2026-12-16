import { useVirtualizer } from '@tanstack/react-virtual';
import { ChevronDown, ChevronRight, ExternalLink, Info, Layers } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Button } from '@/components/ui/Button';
import { Card } from '@/components/ui/Card';
import { Checkbox } from '@/components/ui/Checkbox';
import { localizeRuleGroup } from '@/i18n/ruleStrings';
import { closeApp, getItems, isAutoClosableApp, openInExplorer } from '@/lib/api';
import { formatRelativeTime, truncateMiddle } from '@/lib/format';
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
        {
          rule_id: group.rule_id,
          category: null,
          safety: null,
          min_size: null,
          older_than_days: null,
          path_prefix: null,
          search: null,
        },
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
  const selectedCount = loadedList.filter((i) => Boolean(selectedItems[i.id])).length;
  const allSelected = loadedList.length > 0 && selectedCount === loadedList.length;
  const someSelected = selectedCount > 0 && !allSelected;
  const hasAnyOverride = loadedList.some(
    (i) => Boolean(selectedItems[i.id]) && Boolean(confirmedOverrides[i.id])
  );

  const toScanItemModel = (item: Item) => ({
    id: item.id,
    path: item.path,
    name: item.name,
    isDir: item.is_dir,
    size: item.size,
    sizeOnDisk: item.size_on_disk,
    fileCount: item.file_count,
    modified: item.modified,
    accessed: item.accessed,
    safety: item.safety,
    category: item.category,
    ruleId: item.rule_id ?? undefined,
    flags: {
      cloudSynced: item.flags.cloud_synced,
      cloudPlaceholder: item.flags.cloud_placeholder,
      requiresAdmin: item.flags.requires_admin,
      appRunning: item.flags.app_running ?? undefined,
      inProject: item.flags.in_project ?? undefined,
      locked: item.flags.locked,
      reparsePoint: item.flags.reparse_point,
    },
  });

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
          items: list.map(toScanItemModel),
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
        items: [toScanItemModel(item)],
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
    <Card className="p-0 overflow-hidden mb-2.5">
      <div
        className="flex items-center gap-3 px-4 py-3.5 cursor-pointer hover:bg-surface-2/40 transition-colors"
        onClick={() => setExpanded((v) => !v)}
      >
        <Checkbox
          checked={allSelected}
          indeterminate={someSelected}
          danger={isNotRec}
          ariaLabel={localizedGroup.title}
          onToggle={() => void handleGroupCheckbox()}
        />

        <div className="w-[34px] h-[34px] rounded-[9px] bg-surface-2 grid place-items-center shrink-0">
          <Layers className="w-[18px] h-[18px] text-muted" strokeWidth={1.75} />
        </div>

        <div className="flex-1 min-w-0">
          <div className="font-semibold text-sm truncate">{localizedGroup.title}</div>
          <div className="text-xs text-muted truncate">
            {localizedGroup.item_count} items · {localizedGroup.why}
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
              className="inline-flex items-center px-2.5 py-0.5 rounded-full text-[11.5px] font-medium bg-review/15 text-review border border-review/45 hover:bg-review/25 transition-colors"
            >
              {t('smartClean.closeAppFirst', { app: group.close_apps[0] })}
            </button>
          ) : (
            <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-[11.5px] font-medium bg-review/10 text-review border border-review/35">
              {t('smartClean.closeAppFirst', { app: group.close_apps[0] })}
            </span>
          )
        ) : null}

        {group.requires_admin ? (
          <span className="inline-flex items-center px-2.5 py-0.5 rounded-full text-[11.5px] font-medium bg-review/10 text-review border border-review/35">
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
          {loading && loadedList.length === 0 ? (
            <div className="px-4 py-3 text-xs text-muted">Loading items…</div>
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
                      className="flex items-center gap-3 px-4 pl-11 text-[13px] border-b border-border/60 hover:bg-surface-2/30 focus:bg-surface-2/40"
                    >
                      <Checkbox
                        checked={isChecked}
                        danger={item.safety === 'not_recommended'}
                        ariaLabel={item.name}
                        onToggle={() => handleItemToggle(item)}
                      />
                      <span className="font-semibold truncate max-w-[240px]">{item.name}</span>
                      <span className="flex-1 text-muted truncate text-xs" title={item.path}>
                        {truncateMiddle(item.path, 56)}
                      </span>
                      {item.flags.cloud_synced ? (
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
                      <SizeText
                        bytes={item.size_on_disk}
                        className="min-w-[70px] text-right text-[13px]"
                      />
                      <button
                        type="button"
                        onClick={() => void openInExplorer(scanId, item.id)}
                        aria-label="Open in Explorer"
                        className="w-[24px] h-[24px] rounded-[6px] border border-border text-muted hover:text-text grid place-items-center shrink-0"
                      >
                        <ExternalLink className="w-3 h-3" strokeWidth={1.75} />
                      </button>
                      <button
                        type="button"
                        onClick={() => openItemInfo(item)}
                        aria-label="Item info"
                        className="w-[24px] h-[24px] rounded-[6px] border border-border text-muted hover:text-text grid place-items-center shrink-0"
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
