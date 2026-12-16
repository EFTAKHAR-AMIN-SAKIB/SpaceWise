import { AlertTriangle, CheckCircle2, Eye, Lock, RefreshCw } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import type { Safety } from '@/types/models';
import { cn } from '@/lib/utils';

interface SafetyBadgeProps {
  safety: Safety;
  labelOverride?: string;
  className?: string;
}

const SAFETY_STYLES: Record<Safety, string> = {
  safe: 'bg-safe/15 text-safe',
  rebuildable: 'bg-rebuildable/15 text-[#7FB0FF] dark:text-[#7FB0FF]',
  review: 'bg-review/15 text-review',
  not_recommended: 'bg-notrec/15 text-[#FF8A8A] light:text-notrec',
  locked: 'bg-locked/20 text-muted',
};

const SAFETY_ICONS: Record<Safety, typeof CheckCircle2> = {
  safe: CheckCircle2,
  rebuildable: RefreshCw,
  review: Eye,
  not_recommended: AlertTriangle,
  locked: Lock,
};

export function SafetyBadge({ safety, labelOverride, className }: SafetyBadgeProps) {
  const { t } = useTranslation();
  const Icon = SAFETY_ICONS[safety];
  const label = labelOverride ?? t(`safety.${safety}`);

  return (
    <span
      className={cn(
        'inline-flex items-center gap-1.5 px-2.5 py-0.5 rounded-full text-[11.5px] font-semibold whitespace-nowrap',
        SAFETY_STYLES[safety],
        className
      )}
    >
      <Icon className="w-3 h-3 shrink-0" strokeWidth={2.2} />
      {label}
    </span>
  );
}
