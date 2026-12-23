import { useConnectionSpecPagination } from '@isograph/react';
import { useEffect, useRef } from 'react';
import { iso } from '../../__isograph/iso';
import type { PageSize } from '../../__isograph/types';
import { log } from '../../log';
import type { SelectProps } from '../component';

export const AllTermsPage = iso(`
  field Root.AllTermsPage(pageSize: PageSize)
  "Cleveland appears twice, as the 22nd and the 24th president."
  {
    allTerms(pageSize) {
      number
      Card
    }
  }
`)(({ data, parameters: [pageSize] }) => {
  log('constructing', `Root.AllTermsPage(${pageSize})`);
  return function AllTermsPageComponent({ onSelect }: SelectProps) {
    const page = useConnectionSpecPagination(data.allTerms);
    return (
      <main>
        <h2 className="headline">All terms</h2>
        {page.results.length > 0 && (
          <ol className="favorites">
            {page.results.map(({ number, Card }) => (
              <li key={number}>
                <Card onSelect={onSelect} />
              </li>
            ))}
          </ol>
        )}
        {page.kind === 'Pending' && <p className="next-page">Loading…</p>}
        {page.kind === 'Failed' && (
          <div className="next-page">
            <p>The page did not load.</p>
            <p>{String(page.error)}</p>
            <button type="button" className="step" onClick={page.retry}>
              Retry
            </button>
          </div>
        )}
        {page.kind === 'HasMoreRecords' && (
          <NearEnd fetchMore={page.fetchMore} pageSize={pageSize} />
        )}
      </main>
    );
  };
});

/** Fetches more when the end of the list is within 600px of the screen. */
function NearEnd({
  fetchMore,
  pageSize,
}: {
  readonly fetchMore: (count: number) => void;
  readonly pageSize: PageSize;
}) {
  const end = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const element = end.current;
    if (element == null) return;
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) fetchMore(pageSize);
      },
      // The margin extends only the root, so the root must be the element
      // that scrolls.
      { root: element.closest('.page'), rootMargin: '0px 0px 600px 0px' },
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, [fetchMore, pageSize]);
  return <div ref={end} className="next-page" />;
}
