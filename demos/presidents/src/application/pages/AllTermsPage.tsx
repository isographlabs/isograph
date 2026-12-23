import {
  useConnectionSpecPagination,
  type UseConnectionSpecPaginationArgs,
} from '@isograph/react';
import { brand, getPromiseState, readPromise } from '@isograph/runtime';
import { Suspense, useEffect, useRef } from 'react';
import { iso } from '../../__isograph/iso';
import type { Cursor, Option, PageSize } from '../../__isograph/types';
import { log } from '../../log';
import type { SelectProps } from '../component';

export const AllTermsPage = iso(`
  field Root.AllTermsPage(pageSize: PageSize)
  "Cleveland appears twice, as the 22nd and the 24th president."
  {
    firstPage: allTerms(pageSize, Option<Cursor>.None) {
      edges {
        cursor
        node {
          Card
        }
      }
      pageInfo {
        hasNextPage
        endCursor
      }
    }
    moreTerms: loadable(first: PageSize, after: Option<Cursor>) allTerms(
      first
      after
    ) {
      edges {
        cursor
        node {
          Card
        }
      }
      pageInfo {
        hasNextPage
        endCursor
      }
    }
  }
`)(({ data, parameters: [pageSize] }) => {
  log('constructing', `Root.AllTermsPage(${pageSize})`);

  const loadPage = ({
    first,
    after,
  }: UseConnectionSpecPaginationArgs<Option<Cursor>>) =>
    data.moreTerms(brand<PageSize>(first), after);

  function TermList({ onSelect }: SelectProps) {
    const firstPage = readPromise(data.firstPage);
    const { results, latest } = useConnectionSpecPagination(
      loadPage,
      firstPage.pageInfo,
    );
    const state = getPromiseState(latest);
    return (
      <>
        <ol className="favorites">
          {[...firstPage.edges, ...results].map(
            ({ cursor, node: { Card } }) => (
              <li key={cursor}>
                <Card onSelect={onSelect} />
              </li>
            ),
          )}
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

  return function AllTermsPageComponent({ onSelect }: SelectProps) {
    return (
      <main>
        <h2 className="headline">All terms</h2>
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
