import type { HTMLAttributes, MouseEvent } from 'react';
import { cn } from '@/lib/utils';

interface CardProps extends HTMLAttributes<HTMLDivElement> {
  /** Adds keyboard + hover affordances when the whole card is clickable. */
  interactive?: boolean;
}

export function Card({ className, interactive, onClick, onKeyDown, ...props }: CardProps) {
  const clickable = interactive ?? Boolean(onClick);
  return (
    <div
      role={clickable ? 'button' : undefined}
      tabIndex={clickable ? 0 : undefined}
      onClick={onClick}
      onKeyDown={(e) => {
        onKeyDown?.(e);
        if (clickable && onClick && (e.key === 'Enter' || e.key === ' ') && e.target === e.currentTarget) {
          e.preventDefault();
          onClick(e as unknown as MouseEvent<HTMLDivElement>);
        }
      }}
      className={cn(
        'bg-surface border border-border rounded-card p-[18px]',
        clickable && 'cursor-pointer card-hover',
        className
      )}
      {...props}
    />
  );
}
