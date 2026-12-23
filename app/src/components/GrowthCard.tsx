import { TrendingUp } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useNavigate } from 'react-router-dom';
import { Card } from '@/components/ui/Card';
import { getScanGrowth } from '@/lib/api';
import { formatBytes, formatDateTime, formatRelativeTime } from '@/lib/format';
import { useSettingsStore } from '@/stores/settingsStore';
import type { ScanGrowth } from '@/types/generated';

/** "What grew since the last scan?" Hidden when there is no earlier scan to compare with. */
export function GrowthCard({ scanId }: { scanId: string }) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const lang = useSettingsStore((s) => s.language);
  const [growth, setGrowth] = useState<ScanGrowth | null>(null);

  useEffect(() => {
    let alive = true;
    setGrowth(null);
    getScanGrowth(scanId)
      .then((g) => alive && setGrowth(g))
      .catch(() => {});
    return () => {
      alive = false;
    };
  }, [scanId]);

  if (!growth) return null;
  const diff = growth.total_now - growth.total_before;

  return (
    <section>
      <h2 className="font-display text-[16px] font-semibold mb-1 flex items-center gap-2">
        <TrendingUp className="w-4 h-4 text-brand" />
        {t('growth.title')}
      </h2>
      <p className="text-xs text-muted mb-3" title={formatDateTime(growth.since_ts, lang)}>
        {t(diff >= 0 ? 'growth.more' : 'growth.less', {
          size: formatBytes(Math.abs(diff)),
          time: formatRelativeTime(growth.since_ts, lang),
        })}
      </p>
      <Card className="py-2 px-4">
        {growth.folders.length === 0 ? (
          <p className="text-xs text-muted py-2.5">{t('growth.none')}</p>
        ) : (
          growth.folders.map((f) => (
            <button
              type="button"
              key={f.path}
              title={f.path}
              onClick={() => navigate('/explorer')}
              className="w-full flex items-center gap-3 py-2.5 border-b border-border last:border-b-0 text-left group"
            >
              <span className="min-w-0 flex-1">
                <span className="block text-[13px] font-medium truncate group-hover:text-brand transition-colors">
                  {f.name}
                </span>
                <span className="block text-[11.5px] text-faint truncate">{f.path}</span>
              </span>
              <span className="text-xs text-muted tabular-nums">
                {t('growth.now', { size: formatBytes(f.size_on_disk) })}
              </span>
              <b className="text-[13px] font-semibold tabular-nums text-review w-[84px] text-right">
                +{formatBytes(f.grew_bytes)}
              </b>
            </button>
          ))
        )}
      </Card>
    </section>
  );
}
