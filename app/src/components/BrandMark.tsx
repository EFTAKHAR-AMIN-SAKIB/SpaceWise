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
      <svg
        width={iconDim}
        height={iconDim}
        viewBox="0 0 64 64"
        fill="none"
        xmlns="http://www.w3.org/2000/svg"
        className="shrink-0 drop-shadow-[0_4px_14px_rgba(20,241,217,0.28)]"
        aria-hidden="true"
      >
        <defs>
          <linearGradient id="swBrandGrad" x1="8" y1="8" x2="56" y2="56" gradientUnits="userSpaceOnUse">
            <stop offset="0%" stopColor="#14F1D9" />
            <stop offset="100%" stopColor="#6366F1" />
          </linearGradient>
        </defs>
        <rect width="64" height="64" rx="16" fill="#070B14" />
        <rect
          x="1.5"
          y="1.5"
          width="61"
          height="61"
          rx="14.5"
          stroke="url(#swBrandGrad)"
          strokeOpacity="0.48"
          strokeWidth="1.75"
        />
        <path
          d="M46 21.5A17.5 17.5 0 1 0 49.5 32"
          stroke="url(#swBrandGrad)"
          strokeWidth="4.5"
          strokeLinecap="round"
        />
        <path
          d="M23.5 35.5C23.5 29.5 31 28 33.5 24C36 20 27.5 18 24.5 22.5"
          stroke="#EEF2FF"
          strokeWidth="3.6"
          strokeLinecap="round"
        />
        <path
          d="M26 39.5L31.5 44.5L43 29.5"
          stroke="#14F1D9"
          strokeWidth="4"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      </svg>

      <div className="leading-none">
        <div
          className={cn(
            'font-extrabold tracking-[-0.03em] flex items-baseline',
            size === 'lg' ? 'text-[28px]' : 'text-[18px]'
          )}
        >
          <span className="text-text">Space</span>
          <span className="bg-gradient-to-r from-[#14F1D9] via-[#38BDF8] to-[#6366F1] bg-clip-text text-transparent">
            Wise
          </span>
        </div>
        {showTagline ? (
          <div className="text-[11px] font-medium tracking-[0.08em] uppercase text-muted mt-1">
            Know before you delete
          </div>
        ) : null}
      </div>
    </div>
  );
}
