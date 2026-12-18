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
    const doneTimer = window.setTimeout(() => setPhase('done'), 1150);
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
        'fixed inset-0 z-[60] flex flex-col items-center justify-center bg-bg transition-opacity duration-300 select-none cursor-default',
        phase === 'fading' ? 'opacity-0 pointer-events-none' : 'opacity-100'
      )}
    >
      <div className="flex flex-col items-center gap-6 animate-rise">
        <BrandMark size="lg" showTagline />
        <div className="w-40 h-[3px] rounded-full bg-surface-2 overflow-hidden">
          <div
            className="h-full rounded-full bg-brand"
            style={{ animation: 'spacewise-bar 0.8s cubic-bezier(0.22, 1, 0.36, 1) forwards' }}
          />
        </div>
      </div>
    </div>
  );
}
