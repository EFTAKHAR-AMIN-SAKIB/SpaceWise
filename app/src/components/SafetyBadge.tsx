import { AlertTriangle, CheckCircle2, Eye, Lock, RefreshCw } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import type { Safety } from '@/types/models';
import { cn } from '@/lib/utils';

interface SafetyBadgeProps {
  safety: Safety;
  labelOverride?: string;
  className?: string;
  size?: 'sm' | 'md';
}

export const SAFETY_TEXT: Record<Safety, string> = {
  safe: 'text-safe',
  rebuildable: 'text-rebuildable',
  review: 'text-review',
  not_recommended: 'text-notrec',
  locked: 'text-locked',
};

export const SAFETY_COLOR_VAR: Record<Safety, string> = {
  safe: 'var(--safe)',
  rebuildable: 'var(--rebuildable)',
  review: 'var(--review)',
  not_recommended: 'var(--notrec)',
  locked: 'var(--locked)',
};

const SAFETY_STYLES: Record<Safety, string> = {
  safe: 'bg-safe/12 text-safe border-safe/25',
  rebuildable: 'bg-rebuildable/12 text-rebuildable border-rebuildable/25',
  review: 'bg-review/12 text-review border-review/25',
  not_recommended: 'bg-notrec/12 text-notrec border-notrec/30',
  locked: 'bg-locked/12 text-locked border-locked/25',
};

export const SAFETY_ICONS: Record<Safety, typeof CheckCircle2> = {
  safe: CheckCircle2,
  rebuildable: RefreshCw,
  review: Eye,
  not_recommended: AlertTriangle,
  locked: Lock,
};

export function SafetyBadge({ safety, labelOverride, className, size = 'sm' }: SafetyBadgeProps) {
  const { t } = useTranslation();
  const Icon = SAFETY_ICONS[safety];
  const label = labelOverride ?? t(`safety.${safety}`);

  return (
    <span
      className={cn(
        'inline-flex items-center gap-1.5 rounded-full border font-semibold whitespace-nowrap',
        size === 'sm' ? 'px-2 py-[1px] text-[11px]' : 'px-2.5 py-0.5 text-xs',
        SAFETY_STYLES[safety],
        className
      )}
    >
      <Icon className="w-3 h-3 shrink-0" strokeWidth={2.2} />
      {label}
    </span>
  );
}
