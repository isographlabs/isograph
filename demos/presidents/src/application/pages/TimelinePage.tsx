import { useConnectionSpecPagination } from '@isograph/react';
import { getPromiseState, readPromise } from '@isograph/runtime';
import { Suspense, useEffect, useRef } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';

export const TimelinePage = iso(`
  field Root.TimelinePage(pageSize: Number)
  "Cleveland appears twice, as the 22nd and the 24th president."
  {
    firstPage: allTerms(pageSize, Option.None) {
      edges {
        node {
          number
          TimelineRow
        }
      }
      pageInfo {
        hasNextPage
        endCursor
      }
    }
    moreTerms: loadable(first: Number, after: Option<Cursor>) allTerms(
      first
      after
    ) {
      edges {
        node {
          number
          TimelineRow
        }
      }
      pageInfo {
        hasNextPage
        endCursor
      }
    }
  }
`)(({ data, parameters: [pageSize] }) => {
  log('constructing', `Root.TimelinePage(${pageSize})`);

  function TermList({ onSelect }: SelectProps) {
    const { results, latest } = useConnectionSpecPagination(
      data.moreTerms,
      readPromise(data.firstPage),
    );
    const state = getPromiseState(latest);
    return (
      <>
        <ol className="timeline">
          {results.map(({ node: { number, TimelineRow } }) => (
            <li key={number}>
              <TimelineRow onSelect={onSelect} />
            </li>
          ))}
        </ol>
        {state.kind === 'Pending' && <p className="next-page">Loading…</p>}
        {state.kind === 'Err' && (
          <div className="next-page">
            <p>The page did not load.</p>
            <p>{String(state.error.error)}</p>
            <button type="button" className="step" onClick={state.error.retry}>
              Retry
            </button>
          </div>
        )}
        {state.kind === 'Ok' && state.value.fetchMore != null && (
          <NearEnd fetchMore={state.value.fetchMore} pageSize={pageSize} />
        )}
      </>
    );
  }

  return function TimelinePageComponent({ onSelect }: SelectProps) {
    return (
      <main>
        <h2 className="headline">Timeline</h2>
        <Suspense fallback={<p className="next-page">Loading…</p>}>
          <TermList onSelect={onSelect} />
        </Suspense>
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
  readonly pageSize: number;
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
