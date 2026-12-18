import { AlertCircle } from 'lucide-react';
import type { ReactNode } from 'react';

interface ErrorStateProps {
  title: string;
  message: string;
  action?: ReactNode;
}

export function ErrorState({ title, message, action }: ErrorStateProps) {
  return (
    <div
      role="alert"
      className="rounded-card border border-notrec/35 bg-notrec/[0.07] px-4 py-3 flex items-start gap-3"
    >
      <AlertCircle className="w-[18px] h-[18px] text-notrec shrink-0 mt-0.5" />
      <div className="flex-1 min-w-0">
        <div className="font-semibold text-sm">{title}</div>
        <div className="text-xs text-muted mt-0.5 break-words">{message}</div>
      </div>
      {action}
    </div>
  );
}
