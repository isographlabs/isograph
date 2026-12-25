import { useCell, useConnectionSpecPagination } from '@isograph/react';
import { getPromiseState, readPromise } from '@isograph/runtime';
import { Suspense, useEffect, useRef } from 'react';
import { iso } from '../../__isograph/iso';
import type { Cursor, Option } from '../../__isograph/types';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { ErrorBoundary } from '../components/ErrorBoundary';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const TimelinePage = iso(`
  field Root.TimelinePage(pageSize: Number)
  "Cleveland appears twice, as the 22nd and the 24th president."
  {
    firstPage: presidentsConnection(pageSize, Option.None, 0) {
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
    loadMoreTerms: fn(
      first: Number
      after: Option<Cursor>
      attempt: Number
    ) => presidentsConnection(first, after, attempt) {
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

  // The number of failed requests for the terms after a cursor. The field owns
  // it, so it exists as long as the results of `loadMoreTerms` can be kept.
  const failures = new Map<Cursor | null, number>();
  function loadAfter(first: number, after: Option<Cursor>) {
    const attempt = failures.get(after.value) ?? 0;
    const page = data.getUnsafe().loadMoreTerms(first, after, attempt);
    page[0].promise.catch(() => failures.set(after.value, attempt + 1));
    return page;
  }

  function TermList({ onSelect }: SelectProps) {
    const { firstPage } = useCell(data);
    const { results, requestId, latest } = useConnectionSpecPagination(
      loadAfter,
      readPromise(firstPage),
    );
    return (
      <>
        {/* The requests for these terms have succeeded. */}
        <ol className="timeline">
          {results.map(({ node: { number, TimelineRow } }) => (
            <li key={number}>
              <TimelineRow onSelect={onSelect} />
            </li>
          ))}
        </ol>
        {/* This part shows only the latest request, which can be pending or
            have failed. The key mounts new boundaries for each request, so
            the error of an earlier one goes away. */}
        <ErrorBoundary
          key={requestId}
          fallback={() => {
            const state = getPromiseState(latest);
            return (
              state.kind === 'Err' && (
                <div className="next-page">
                  <p>The page did not load.</p>
                  <p>{String(state.error.error)}</p>
                  <button
                    type="button"
                    className="step"
                    onClick={state.error.retry}
                  >
                    Retry
                  </button>
                </div>
              )
            );
          }}
        >
          <Suspense fallback={<p className="next-page">Loading…</p>}>
            <ReadPromiseWrapper wrapper={latest}>
              {({ fetchMore }) =>
                fetchMore != null && (
                  <NearEnd fetchMore={fetchMore} pageSize={pageSize} />
                )
              }
            </ReadPromiseWrapper>
          </Suspense>
        </ErrorBoundary>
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
    return () => {
      observer.disconnect();
      // `disconnect` keeps the entries that already wait for the callback.
      observer.takeRecords();
    };
  }, [fetchMore, pageSize]);
  return <div ref={end} className="next-page" />;
}
