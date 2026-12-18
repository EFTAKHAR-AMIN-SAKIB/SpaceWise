import { ExternalLink, Info } from 'lucide-react';
import type { CSSProperties, ReactNode } from 'react';
import { useTranslation } from 'react-i18next';
import { SafetyBadge } from '@/components/SafetyBadge';
import { SizeText } from '@/components/SizeText';
import { Checkbox } from '@/components/ui/Checkbox';
import { formatRelativeTime, truncateMiddle } from '@/lib/format';
import { useSettingsStore } from '@/stores/settingsStore';
import type { Item } from '@/types/generated';

interface ItemRowProps {
  item: Item;
  checked: boolean;
  onToggle: () => void;
  onOpen: () => void;
  onInfo: () => void;
  badge?: ReactNode;
  style?: CSSProperties;
}

/** A single file/folder row used by Categories and Large & Old. */
export function ItemRow({ item, checked, onToggle, onOpen, onInfo, badge, style }: ItemRowProps) {
  const { t } = useTranslation();
  const lang = useSettingsStore((s) => s.language);
  const isLocked = item.flags.locked || item.safety === 'locked';

  return (
    <div
      style={style}
      tabIndex={0}
      onKeyDown={(e) => {
        if (e.key === ' ') {
          e.preventDefault();
          onToggle();
        } else if (e.key === 'Enter') {
          e.preventDefault();
          onInfo();
        }
      }}
      className="group flex items-center gap-3 px-4 border-b border-border/70 hover:bg-surface-2/50 focus:bg-surface-2/60 outline-none"
    >
      <Checkbox
        checked={checked}
        locked={isLocked}
        danger={item.safety === 'not_recommended'}
        title={isLocked ? t('smartClean.lockedTooltip') : undefined}
        ariaLabel={item.name}
        onToggle={onToggle}
      />
      <div className="flex-1 min-w-0">
        <div className="flex items-center gap-2">
          <span className="font-medium text-[13.5px] truncate" title={item.name}>
            {item.name}
          </span>
          {badge}
        </div>
        <div className="text-xs text-faint truncate" title={item.path}>
          {truncateMiddle(item.path, 70)}
        </div>
      </div>
      <span className="text-xs text-muted whitespace-nowrap hidden md:inline">
        {formatRelativeTime(item.modified, lang)}
      </span>
      <SafetyBadge safety={item.safety} />
      <SizeText bytes={item.size_on_disk} className="w-[76px] text-right text-[13px]" />
      <div className="flex items-center gap-0.5 opacity-60 group-hover:opacity-100 transition-opacity">
        <button
          type="button"
          onClick={onOpen}
          className="icon-btn"
          aria-label={t('explorer.openInExplorer')}
          title={t('explorer.openInExplorer')}
        >
          <ExternalLink className="w-3.5 h-3.5" />
        </button>
        <button
          type="button"
          onClick={onInfo}
          className="icon-btn"
          aria-label={t('smartClean.moreInfo')}
          title={t('smartClean.moreInfo')}
        >
          <Info className="w-3.5 h-3.5" />
        </button>
      </div>
    </div>
  );
}
