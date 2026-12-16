import { AlertCircle } from 'lucide-react';
import type { ReactNode } from 'react';
import { Card } from '@/components/ui/Card';

interface ErrorStateProps {
  title: string;
  message: string;
  action?: ReactNode;
}

export function ErrorState({ title, message, action }: ErrorStateProps) {
  return (
    <Card className="border-notrec/40 bg-notrec/5 flex items-start gap-3">
      <AlertCircle className="w-5 h-5 text-notrec shrink-0 mt-0.5" />
      <div className="flex-1">
        <div className="font-semibold text-sm">{title}</div>
        <div className="text-xs text-muted mt-1">{message}</div>
      </div>
      {action}
    </Card>
  );
}
