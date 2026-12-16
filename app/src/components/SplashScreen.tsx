import { useEffect, useState } from 'react';
import { cn } from '@/lib/utils';

export function SplashScreen() {
  const [phase, setPhase] = useState<'visible' | 'fading' | 'done'>(() => {
    if (
      typeof window !== 'undefined' &&
      window.matchMedia?.('(prefers-reduced-motion: reduce)').matches
    ) {
      return 'done';
    }
    return 'visible';
  });

  useEffect(() => {
    if (phase === 'done') return;
    const fadeTimer = window.setTimeout(() => setPhase('fading'), 950);
    const doneTimer = window.setTimeout(() => setPhase('done'), 1300);
    return () => {
      window.clearTimeout(fadeTimer);
      window.clearTimeout(doneTimer);
    };
  }, [phase]);

  if (phase === 'done') return null;

  return (
    <div
      onClick={() => setPhase('done')}
      className={cn(
        'fixed inset-0 z-50 flex flex-col items-center justify-center bg-bg transition-opacity duration-300 select-none cursor-pointer',
        phase === 'fading' ? 'opacity-0 pointer-events-none' : 'opacity-100'
      )}
    >
      <div
        className="relative flex flex-col items-center gap-4 px-10 py-8 rounded-2xl border border-border/70 bg-surface/85 backdrop-blur-md shadow-2xl"
        style={{ animation: 'spacewise-pop 0.55s cubic-bezier(0.16, 1, 0.3, 1) both' }}
      >
        <div
          className="absolute -inset-8 rounded-full opacity-30 blur-2xl pointer-events-none"
          style={{
            background:
              'radial-gradient(circle, rgba(20,241,217,0.55), rgba(99,102,241,0.35), transparent 72%)',
            animation: 'spacewise-orb 2.4s ease-in-out infinite',
          }}
        />

        <div className="relative flex items-center gap-3.5">
          <svg
            width={58}
            height={58}
            viewBox="0 0 64 64"
            fill="none"
            xmlns="http://www.w3.org/2000/svg"
            className="shrink-0 drop-shadow-[0_6px_18px_rgba(20,241,217,0.35)]"
            aria-hidden="true"
          >
            <defs>
              <linearGradient id="swSplashGrad" x1="8" y1="8" x2="56" y2="56" gradientUnits="userSpaceOnUse">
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
              stroke="url(#swSplashGrad)"
              strokeOpacity="0.55"
              strokeWidth="1.75"
            />
            <path
              d="M46 21.5A17.5 17.5 0 1 0 49.5 32"
              stroke="url(#swSplashGrad)"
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
            <div className="font-extrabold text-[30px] flex items-baseline">
              <span
                className="text-text inline-block"
                style={{ animation: 'spacewise-word-in 0.45s cubic-bezier(0.16, 1, 0.3, 1) 0.05s both' }}
              >
                Space
              </span>
              <span
                className="bg-gradient-to-r from-[#14F1D9] via-[#38BDF8] to-[#6366F1] bg-clip-text text-transparent inline-block"
                style={{ animation: 'spacewise-word-in 0.5s cubic-bezier(0.16, 1, 0.3, 1) 0.16s both' }}
              >
                Wise
              </span>
            </div>
            <div
              className="text-[11px] font-medium tracking-[0.11em] uppercase text-muted mt-1.5"
              style={{ animation: 'spacewise-tagline-in 0.45s ease-out 0.28s both' }}
            >
              Know before you delete
            </div>
          </div>
        </div>

        <div className="w-52 h-1 rounded-full bg-surface-2 overflow-hidden mt-1 relative">
          <div
            className="h-full rounded-full"
            style={{
              background: 'linear-gradient(90deg, #14F1D9, #38BDF8, #6366F1)',
              animation: 'spacewise-bar 0.9s cubic-bezier(0.22, 1, 0.36, 1) forwards',
            }}
          />
        </div>
      </div>
    </div>
  );
}
