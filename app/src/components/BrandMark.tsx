import { cn } from '@/lib/utils';

interface BrandMarkProps {
  size?: 'sm' | 'lg';
  showTagline?: boolean;
  className?: string;
}

export function BrandMark({ size = 'sm', showTagline = false, className }: BrandMarkProps) {
  const iconDim = size === 'lg' ? 56 : 32;

  return (
    <div className={cn('inline-flex items-center gap-2.5 select-none', className)}>
      <img
        src="/spacewise-icon.png"
        alt=""
        width={iconDim}
        height={iconDim}
        draggable={false}
        className="shrink-0 rounded-[9px]"
        aria-hidden="true"
      />
      <div className="leading-none">
        <div
          className={cn(
            'font-display font-bold tracking-[-0.015em]',
            size === 'lg' ? 'text-[30px]' : 'text-[17px]'
          )}
        >
          <span className="text-text">Space</span>
          <span className="text-brand">Wise</span>
        </div>
        {showTagline ? (
          <div className="text-[11px] font-medium tracking-[0.1em] uppercase text-muted mt-1.5">
            Know before you delete
          </div>
        ) : null}
      </div>
    </div>
  );
}
