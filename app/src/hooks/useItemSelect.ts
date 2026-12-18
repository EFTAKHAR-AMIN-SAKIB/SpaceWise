import { useCallback } from 'react';
import { useTranslation } from 'react-i18next';
import { useSelectionStore } from '@/stores/selectionStore';
import { useUiStore } from '@/stores/uiStore';
import type { Item, TreeNodeDto } from '@/types/generated';
import type { ScanItem } from '@/types/models';

type SelectableItem = Item | TreeNodeDto;

/** Converts a backend item/node into the UI ScanItem model used by dialogs. */
export function toScanItem(item: SelectableItem): ScanItem {
  return {
    id: item.id,
    path: item.path,
    name: item.name,
    isDir: item.is_dir,
    size: item.size,
    sizeOnDisk: item.size_on_disk,
    fileCount: item.file_count,
    modified: item.modified,
    accessed: 'accessed' in item ? item.accessed : item.modified,
    safety: item.safety,
    category: item.category,
    ruleId: 'rule_id' in item ? (item.rule_id ?? undefined) : undefined,
    flags: {
      cloudSynced: item.flags.cloud_synced,
      cloudPlaceholder: item.flags.cloud_placeholder,
      requiresAdmin: item.flags.requires_admin,
      appRunning: item.flags.app_running ?? undefined,
      inProject: item.flags.in_project ?? undefined,
      locked: item.flags.locked,
      reparsePoint: item.flags.reparse_point,
    },
  };
}

interface OverrideText {
  impact?: string;
  undo?: string;
  runningApp?: string;
}

/**
 * One place that decides what clicking a checkbox does:
 * - Locked → nothing (the checkbox is disabled anyway).
 * - Not recommended and not yet confirmed → opens the override dialog
 *   (red impact text + checkbox + type DELETE) instead of silently ignoring the click.
 * - Everything else → toggles the item in the selection cart.
 */
export function useItemSelect() {
  const { t } = useTranslation();
  const selectedItems = useSelectionStore((s) => s.selectedItems);
  const confirmedOverrides = useSelectionStore((s) => s.confirmedOverrides);
  const toggleItem = useSelectionStore((s) => s.toggleItem);
  const openOverride = useUiStore((s) => s.openOverride);

  const toggle = useCallback(
    (item: SelectableItem, text: OverrideText = {}) => {
      if (item.safety === 'locked' || item.flags.locked) return;
      if (
        item.safety === 'not_recommended' &&
        !confirmedOverrides[item.id] &&
        !selectedItems[item.id]
      ) {
        openOverride({
          title: item.name,
          impact: text.impact ?? t('override.genericImpact'),
          undo: text.undo ?? t('override.genericUndo'),
          runningApp: text.runningApp ?? item.flags.app_running ?? undefined,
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
    },
    [confirmedOverrides, selectedItems, openOverride, toggleItem, t]
  );

  return { toggle, selectedItems };
}
