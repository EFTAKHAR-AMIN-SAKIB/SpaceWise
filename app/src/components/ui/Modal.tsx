import { useEffect, useRef, type ReactNode } from 'react';
import { cn } from '@/lib/utils';

interface ModalProps {
  open: boolean;
  onClose?: () => void;
  /** When false, Escape and backdrop clicks do nothing (e.g. while cleaning). */
  dismissible?: boolean;
  className?: string;
  tone?: 'default' | 'danger';
  zIndex?: 'z-40' | 'z-50';
  labelledBy?: string;
  children: ReactNode;
}

/** Stack of open dialogs so Escape only closes the top-most one. */
const openStack: number[] = [];
let nextId = 1;

/** True when any centered dialog is open (used by the side drawer). */
export function isAnyModalOpen(): boolean {
  return openStack.length > 0;
}

/** Shared centered dialog: backdrop, Escape-to-close, focus-safe click handling. */
export function Modal({
  open,
  onClose,
  dismissible = true,
  className,
  tone = 'default',
  zIndex = 'z-40',
  labelledBy,
  children,
}: ModalProps) {
  const idRef = useRef(0);
  if (idRef.current === 0) idRef.current = nextId++;

  useEffect(() => {
    if (!open) return;
    const id = idRef.current;
    openStack.push(id);
    return () => {
      const idx = openStack.lastIndexOf(id);
      if (idx >= 0) openStack.splice(idx, 1);
    };
  }, [open]);

  useEffect(() => {
    if (!open || !dismissible || !onClose) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && openStack[openStack.length - 1] === idRef.current) {
        e.stopPropagation();
        onClose();
      }
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [open, dismissible, onClose]);

  if (!open) return null;

  return (
    <div
      className={cn('fixed inset-0 grid place-items-center bg-overlay/60 p-4 animate-fade', zIndex)}
      onClick={() => (dismissible ? onClose?.() : undefined)}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-labelledby={labelledBy}
        className={cn(
          'w-[520px] max-w-full max-h-[88vh] overflow-y-auto bg-surface border rounded-[16px] p-6 shadow-float animate-rise',
          tone === 'danger' ? 'border-notrec/35' : 'border-border',
          className
        )}
        onClick={(e) => e.stopPropagation()}
      >
        {children}
      </div>
    </div>
  );
}
