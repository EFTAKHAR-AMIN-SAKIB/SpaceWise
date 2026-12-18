import type { ButtonHTMLAttributes } from 'react';
import { cn } from '@/lib/utils';

type ButtonVariant = 'primary' | 'secondary' | 'danger' | 'ghost' | 'quiet';
type ButtonSize = 'sm' | 'md' | 'lg';

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: ButtonSize;
}

const VARIANT_CLASSES: Record<ButtonVariant, string> = {
  primary:
    'bg-brand text-[var(--brand-fg)] font-semibold shadow-[inset_0_1px_0_rgb(255_255_255/0.18)] hover:brightness-[1.06] active:brightness-95',
  secondary:
    'bg-raised text-text border border-border font-medium hover:border-[var(--border-strong)] hover:bg-surface-2',
  danger:
    'bg-notrec text-white font-semibold shadow-[inset_0_1px_0_rgb(255_255_255/0.16)] hover:brightness-[1.06] active:brightness-95',
  ghost: 'text-muted hover:text-text hover:bg-surface-2',
  quiet: 'text-brand font-medium hover:bg-brand/10',
};

const SIZE_CLASSES: Record<ButtonSize, string> = {
  sm: 'h-8 px-3 text-xs rounded-btn',
  md: 'h-9 px-4 text-sm rounded-btn',
  lg: 'h-11 px-5 text-[15px] rounded-[11px]',
};

export function Button({
  variant = 'secondary',
  size = 'md',
  className,
  type = 'button',
  disabled,
  ...props
}: ButtonProps) {
  return (
    <button
      type={type}
      disabled={disabled}
      className={cn(
        'inline-flex items-center justify-center gap-2 whitespace-nowrap transition-[filter,background-color,border-color,color] duration-150 disabled:opacity-40 disabled:cursor-not-allowed disabled:hover:brightness-100',
        VARIANT_CLASSES[variant],
        SIZE_CLASSES[size],
        className
      )}
      {...props}
    />
  );
}
