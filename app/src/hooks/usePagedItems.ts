import { useCallback, useEffect, useRef, useState } from 'react';
import { EMPTY_FILTER, getItems } from '@/lib/api';
import type { Item, ItemsFilter } from '@/types/generated';

interface PagedItemsOptions {
  scanId: string | null;
  filter: Partial<ItemsFilter>;
  sort: string;
  pageSize?: number;
  /** Any value that should trigger a reload (e.g. scanRevision). */
  revision?: number;
}

/**
 * Loads a filtered, sorted list of scan items page by page.
 * Ignores stale responses, so typing quickly in a search box never shows
 * results for an older query.
 */
export function usePagedItems({ scanId, filter, sort, pageSize = 150, revision = 0 }: PagedItemsOptions) {
  const [items, setItems] = useState<Item[]>([]);
  const [total, setTotal] = useState(0);
  const [page, setPage] = useState(0);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const requestRef = useRef(0);
  const filterKey = JSON.stringify(filter);

  const load = useCallback(
    async (targetPage: number, append: boolean) => {
      if (!scanId) return;
      const requestId = ++requestRef.current;
      setLoading(true);
      setError(null);
      try {
        const res = await getItems(
          scanId,
          { ...EMPTY_FILTER, ...(JSON.parse(filterKey) as Partial<ItemsFilter>) },
          sort,
          targetPage,
          pageSize
        );
        if (requestId !== requestRef.current) return;
        setTotal(res.total);
        setPage(targetPage);
        setItems((prev) => (append ? [...prev, ...res.items] : res.items));
      } catch (err) {
        if (requestId !== requestRef.current) return;
        setError(err instanceof Error ? err.message : String(err));
      } finally {
        if (requestId === requestRef.current) setLoading(false);
      }
    },
    [scanId, filterKey, sort, pageSize]
  );

  useEffect(() => {
    if (!scanId) {
      setItems([]);
      setTotal(0);
      return;
    }
    void load(0, false);
  }, [load, scanId, revision]);

  const loadMore = useCallback(() => void load(page + 1, true), [load, page]);

  return { items, total, loading, error, loadMore, hasMore: items.length < total };
}
