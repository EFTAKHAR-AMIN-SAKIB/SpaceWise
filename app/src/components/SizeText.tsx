import { formatBytes } from '@/lib/format';
import { cn } from '@/lib/utils';

interface SizeTextProps {
  bytes: number;
  className?: string;
}

export function SizeText({ bytes, className }: SizeTextProps) {
  return <span className={cn('tabular-nums font-semibold', className)}>{formatBytes(bytes)}</span>;
}
