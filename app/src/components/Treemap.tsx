import { hierarchy, treemap, treemapSquarify, type HierarchyRectangularNode } from 'd3-hierarchy';
import { useEffect, useMemo, useRef, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { SafetyBadge } from '@/components/SafetyBadge';
import { formatBytes, formatCount, truncateMiddle } from '@/lib/format';
import { useSettingsStore } from '@/stores/settingsStore';
import type { Safety, TreeNodeDto } from '@/types/generated';

interface TreemapDatum {
  id: number;
  name: string;
  size: number;
  node?: TreeNodeDto;
  children?: TreemapDatum[];
}

interface TreemapProps {
  nodes: TreeNodeDto[];
  onDrill: (node: TreeNodeDto) => void;
  onContextAction: (action: 'explorer' | 'cart' | 'copy', node: TreeNodeDto) => void;
}

const TILE_VAR: Record<Safety, string> = {
  safe: 'var(--safe)',
  rebuildable: 'var(--rebuildable)',
  review: 'var(--review)',
  not_recommended: 'var(--notrec)',
  locked: 'var(--locked)',
};

const tileFill = (s: Safety) => `color-mix(in srgb, ${TILE_VAR[s]} 20%, var(--surface))`;
const tileBorder = (s: Safety) => `color-mix(in srgb, ${TILE_VAR[s]} 45%, transparent)`;

const HEIGHT = 290;

export function Treemap({ nodes, onDrill, onContextAction }: TreemapProps) {
  const { t } = useTranslation();
  const lang = useSettingsStore((s) => s.language);
  const containerRef = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(800);
  const [hovered, setHovered] = useState<TreeNodeDto | null>(null);
  const [menu, setMenu] = useState<{ x: number; y: number; node: TreeNodeDto } | null>(null);

  useEffect(() => {
    const el = containerRef.current;
    if (!el || typeof ResizeObserver === 'undefined') return;
    setWidth(Math.max(320, el.clientWidth));
    const ro = new ResizeObserver((entries) => {
      const rect = entries[0]?.contentRect;
      if (rect && rect.width > 0) setWidth(rect.width);
    });
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  useEffect(() => {
    if (!menu) return;
    const close = () => setMenu(null);
    window.addEventListener('click', close);
    return () => window.removeEventListener('click', close);
  }, [menu]);

  const leaves = useMemo<HierarchyRectangularNode<TreemapDatum>[]>(() => {
    const nonZero = nodes.filter((n) => n.size_on_disk > 0).slice(0, 60);
    if (nonZero.length === 0) return [];

    const rootDatum: TreemapDatum = {
      id: 0,
      name: 'root',
      size: 0,
      children: nonZero.map((node) => ({
        id: node.id,
        name: node.name,
        size: node.size_on_disk,
        node,
      })),
    };

    const root = hierarchy<TreemapDatum>(rootDatum)
      .sum((d) => (d.children ? 0 : d.size))
      .sort((a, b) => (b.value ?? 0) - (a.value ?? 0));

    const layout = treemap<TreemapDatum>()
      .tile(treemapSquarify)
      .size([width, HEIGHT])
      .paddingInner(4);

    return layout(root).leaves();
  }, [nodes, width]);

  return (
    <div className="space-y-2.5">
      <div
        ref={containerRef}
        className="relative w-full rounded-[12px] overflow-hidden bg-surface-2/50"
        style={{ height: `${HEIGHT}px` }}
      >
        {leaves.length === 0 ? (
          <div className="absolute inset-0 grid place-items-center text-xs text-muted">
            {t('explorer.emptyFolder')}
          </div>
        ) : null}
        {leaves.map((leaf) => {
          const node = leaf.data.node;
          if (!node) return null;
          const w = Math.max(0, leaf.x1 - leaf.x0);
          const h = Math.max(0, leaf.y1 - leaf.y0);
          const showLabel = w >= 72 && h >= 36;

          return (
            <button
              key={node.id}
              type="button"
              onClick={() => onDrill(node)}
              onMouseEnter={() => setHovered(node)}
              onMouseLeave={() => setHovered((cur) => (cur?.id === node.id ? null : cur))}
              onContextMenu={(e) => {
                e.preventDefault();
                const rect = containerRef.current?.getBoundingClientRect();
                const relX = rect ? e.clientX - rect.left : e.clientX;
                const relY = rect ? e.clientY - rect.top : e.clientY;
                setMenu({
                  x: Math.min(Math.max(8, relX), Math.max(8, width - 190)),
                  y: Math.min(Math.max(8, relY), HEIGHT - 120),
                  node,
                });
              }}
              style={{
                left: `${leaf.x0}px`,
                top: `${leaf.y0}px`,
                width: `${w}px`,
                height: `${h}px`,
                backgroundColor: tileFill(node.safety),
                borderColor: tileBorder(node.safety),
              }}
              className="absolute border rounded-[8px] p-2 text-left overflow-hidden hover:brightness-110 hover:ring-1 hover:ring-text/30 transition"
            >
              {showLabel ? (
                <div className="flex flex-col justify-between h-full">
                  <span className="text-xs font-semibold truncate">{node.name}</span>
                  <span className="text-[11px] font-bold tabular-nums text-text/90">
                    {formatBytes(node.size_on_disk)}
                  </span>
                </div>
              ) : null}
            </button>
          );
        })}

        {menu ? (
          <div
            className="absolute z-30 w-[190px] bg-raised border border-[var(--border-strong)] rounded-[10px] shadow-float p-1 text-xs"
            style={{ left: `${menu.x}px`, top: `${menu.y}px` }}
            onClick={(e) => e.stopPropagation()}
          >
            <button
              type="button"
              onClick={() => {
                onContextAction('explorer', menu.node);
                setMenu(null);
              }}
              className="w-full text-left px-2.5 py-1.5 rounded-[7px] hover:bg-surface-2"
            >
              {t('explorer.openInExplorer')}
            </button>
            <button
              type="button"
              disabled={menu.node.flags.locked || menu.node.safety === 'locked'}
              onClick={() => {
                onContextAction('cart', menu.node);
                setMenu(null);
              }}
              className="w-full text-left px-2.5 py-1.5 rounded-[7px] hover:bg-surface-2 disabled:opacity-40 disabled:cursor-not-allowed"
            >
              {t('explorer.addToCart')}
            </button>
            <button
              type="button"
              onClick={() => {
                onContextAction('copy', menu.node);
                setMenu(null);
              }}
              className="w-full text-left px-2.5 py-1.5 rounded-[7px] hover:bg-surface-2"
            >
              {t('explorer.copyPath')}
            </button>
          </div>
        ) : null}
      </div>

      <div className="min-h-[26px] flex items-center gap-2 text-xs text-muted px-1">
        {hovered ? (
          <>
            <SafetyBadge safety={hovered.safety} />
            <span className="font-semibold text-text truncate">{hovered.name}</span>
            <span className="truncate flex-1">{truncateMiddle(hovered.path, 68)}</span>
            <span className="tabular-nums whitespace-nowrap">
              {formatBytes(hovered.size_on_disk)} · {t('app.filesShort', { formattedCount: formatCount(hovered.file_count, lang) })}
            </span>
          </>
        ) : (
          <span>{t('explorer.hoverHint')}</span>
        )}
      </div>
    </div>
  );
}
