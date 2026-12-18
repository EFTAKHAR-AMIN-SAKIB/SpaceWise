import { useEffect, useState } from 'react';
import { cn } from '@/lib/utils';

interface NumberFieldProps {
  value: number;
  min: number;
  max?: number;
  /** Called only when the user finishes (blur or Enter), with a clamped value. */
  onCommit: (value: number) => void;
  suffix?: string;
  className?: string;
  ariaLabel?: string;
}

/**
 * A number input that lets the user type freely and only applies the value
 * when they're done. (Clamping on every keystroke made "2000" impossible to
 * type because "2" was instantly bumped up to the minimum.)
 */
export function NumberField({ value, min, max, onCommit, suffix, className, ariaLabel }: NumberFieldProps) {
  const [draft, setDraft] = useState(String(value));

  useEffect(() => {
    setDraft(String(value));
  }, [value]);

  const commit = () => {
    const parsed = Number.parseInt(draft, 10);
    if (!Number.isFinite(parsed)) {
      setDraft(String(value));
      return;
    }
    const clamped = Math.min(max ?? Number.MAX_SAFE_INTEGER, Math.max(min, parsed));
    setDraft(String(clamped));
    if (clamped !== value) onCommit(clamped);
  };

  return (
    <div className={cn('inline-flex items-center rounded-btn border border-border bg-bg focus-within:border-brand', className)}>
      <input
        type="text"
        inputMode="numeric"
        aria-label={ariaLabel}
        value={draft}
        onChange={(e) => setDraft(e.target.value.replace(/[^0-9]/g, ''))}
        onBlur={commit}
        onKeyDown={(e) => {
          if (e.key === 'Enter') (e.target as HTMLInputElement).blur();
          if (e.key === 'Escape') {
            setDraft(String(value));
            (e.target as HTMLInputElement).blur();
          }
        }}
        className="w-full min-w-0 bg-transparent px-2.5 py-1.5 text-sm text-text tabular-nums outline-none"
      />
      {suffix ? <span className="pr-2.5 text-xs text-muted">{suffix}</span> : null}
    </div>
  );
}
