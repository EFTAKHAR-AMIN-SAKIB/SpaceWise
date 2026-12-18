import { AlertTriangle, Info, ShieldCheck } from 'lucide-react';
import type { ReactNode } from 'react';
import { cn } from '@/lib/utils';

type NoticeTone = 'info' | 'warn' | 'danger' | 'calm';

const TONES: Record<NoticeTone, { box: string; icon: typeof Info; iconClass: string }> = {
  info: { box: 'bg-rebuildable/[0.07] border-rebuildable/25', icon: Info, iconClass: 'text-rebuildable' },
  warn: { box: 'bg-review/[0.08] border-review/30', icon: AlertTriangle, iconClass: 'text-review' },
  danger: { box: 'bg-notrec/[0.07] border-notrec/30', icon: AlertTriangle, iconClass: 'text-notrec' },
  calm: { box: 'bg-brand/[0.06] border-brand/25', icon: ShieldCheck, iconClass: 'text-brand' },
};

interface NoticeProps {
  tone?: NoticeTone;
  children: ReactNode;
  action?: ReactNode;
  className?: string;
}

/** Inline banner for helpful context, warnings and reassurance. */
export function Notice({ tone = 'info', children, action, className }: NoticeProps) {
  const { box, icon: Icon, iconClass } = TONES[tone];
  return (
    <div
      className={cn(
        'flex flex-wrap items-center gap-x-3 gap-y-2 rounded-[12px] border px-4 py-2.5 text-[13px]',
        box,
        className
      )}
    >
      <Icon className={cn('w-4 h-4 shrink-0', iconClass)} />
      <div className="flex-1 min-w-[200px] leading-snug">{children}</div>
      {action ? <div className="flex items-center gap-2">{action}</div> : null}
    </div>
  );
}
