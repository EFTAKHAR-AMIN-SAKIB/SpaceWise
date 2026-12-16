import { useEffect, useState } from 'react';
import { BrandMark } from '@/components/BrandMark';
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
    const fadeTimer = window.setTimeout(() => setPhase('fading'), 850);
    const doneTimer = window.setTimeout(() => setPhase('done'), 1200);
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
        className="relative flex flex-col items-center gap-4 px-8 py-7 rounded-2xl border border-border/60 bg-surface/80 backdrop-blur-md shadow-2xl"
        style={{ animation: 'spacewise-pop 0.55s cubic-bezier(0.16, 1, 0.3, 1) both' }}
      >
        <div
          className="absolute -inset-6 rounded-full opacity-25 blur-2xl pointer-events-none"
          style={{
            background: 'radial-gradient(circle, rgba(45,212,191,0.55), rgba(59,130,246,0.25), transparent 70%)',
          }}
        />
        <BrandMark size="lg" showTagline />
        <div className="w-44 h-1 rounded-full bg-surface-2 overflow-hidden mt-1">
          <div
            className="h-full rounded-full"
            style={{
              background: 'linear-gradient(90deg, #2DD4BF, #3B82F6)',
              animation: 'spacewise-bar 0.85s ease-out forwards',
            }}
          />
        </div>
      </div>
    </div>
  );
}
