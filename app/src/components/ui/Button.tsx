import type { ButtonHTMLAttributes } from 'react';
import { cn } from '@/lib/utils';

type ButtonVariant = 'primary' | 'secondary' | 'danger' | 'ghost';
type ButtonSize = 'sm' | 'md' | 'lg';

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: ButtonSize;
}

const VARIANT_CLASSES: Record<ButtonVariant, string> = {
  primary: 'bg-brand text-[var(--brand-fg)] font-semibold hover:opacity-90',
  secondary: 'bg-surface-2 text-text border border-border font-medium hover:border-muted/60',
  danger: 'bg-notrec text-white font-semibold hover:opacity-90',
  ghost: 'text-muted hover:text-text hover:bg-surface-2',
};

const SIZE_CLASSES: Record<ButtonSize, string> = {
  sm: 'px-3 py-1.5 text-xs rounded-btn',
  md: 'px-4 py-2 text-sm rounded-btn',
  lg: 'px-5 py-2.5 text-sm rounded-btn',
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
        'inline-flex items-center justify-center gap-2 transition-opacity duration-150 disabled:opacity-40 disabled:cursor-not-allowed',
        VARIANT_CLASSES[variant],
        SIZE_CLASSES[size],
        className
      )}
      {...props}
    />
  );
}
