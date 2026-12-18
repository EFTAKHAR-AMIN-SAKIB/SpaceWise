import { Check, Lock, Minus } from 'lucide-react';
import { cn } from '@/lib/utils';

interface CheckboxProps {
  checked?: boolean;
  indeterminate?: boolean;
  locked?: boolean;
  danger?: boolean;
  title?: string;
  ariaLabel?: string;
  onToggle?: () => void;
}

export function Checkbox({
  checked = false,
  indeterminate = false,
  locked = false,
  danger = false,
  title,
  ariaLabel,
  onToggle,
}: CheckboxProps) {
  if (locked) {
    return (
      <span
        role="img"
        title={title}
        aria-label={ariaLabel ?? title}
        className="w-[18px] h-[18px] rounded-[5px] border border-locked/40 bg-locked/15 text-locked grid place-items-center shrink-0 cursor-not-allowed"
      >
        <Lock className="w-[11px] h-[11px]" strokeWidth={2.2} />
      </span>
    );
  }

  const on = checked || indeterminate;

  return (
    <button
      type="button"
      role="checkbox"
      aria-checked={indeterminate ? 'mixed' : checked}
      aria-label={ariaLabel}
      title={title}
      onClick={(e) => {
        e.stopPropagation();
        onToggle?.();
      }}
      onKeyDown={(e) => e.stopPropagation()}
      className={cn(
        'w-[18px] h-[18px] rounded-[5px] border-[1.5px] grid place-items-center shrink-0 transition-colors duration-150',
        on
          ? danger
            ? 'bg-notrec border-notrec text-white'
            : 'bg-brand border-brand text-[var(--brand-fg)]'
          : danger
            ? 'border-notrec/60 bg-transparent hover:border-notrec hover:bg-notrec/10'
            : 'border-[var(--border-strong)] bg-transparent hover:border-brand hover:bg-brand/10'
      )}
    >
      {indeterminate ? (
        <Minus className="w-3 h-3" strokeWidth={3} />
      ) : checked ? (
        <Check className="w-3 h-3" strokeWidth={3} />
      ) : null}
    </button>
  );
}
