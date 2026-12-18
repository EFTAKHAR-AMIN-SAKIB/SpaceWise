import type { ReactNode } from 'react';
import { Card } from '@/components/ui/Card';

interface EmptyStateProps {
  icon: ReactNode;
  title: string;
  description: string;
  action?: ReactNode;
}

export function EmptyState({ icon, title, description, action }: EmptyStateProps) {
  return (
    <Card className="flex flex-col items-center justify-center text-center py-14 px-6 border-dashed bg-transparent">
      <div className="w-12 h-12 rounded-[14px] bg-surface-2 border border-border grid place-items-center text-muted mb-4">
        {icon}
      </div>
      <h3 className="font-display text-[17px] font-semibold mb-1.5">{title}</h3>
      <p className="text-sm text-muted max-w-md mb-5 leading-relaxed">{description}</p>
      {action}
    </Card>
  );
}
