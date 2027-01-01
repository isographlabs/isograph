import {
  useCell,
  useConnectionSpecPagination,
  type UsePaginationReturnValue,
} from '@isograph/react';
import { mapCell } from '@isograph/runtime';
import { useCallback, useEffect, useRef } from 'react';
import { iso } from '../../__isograph/iso';
import type { Root__TimelinePage__param } from '../../__isograph/entities/Root/fields/TimelinePage/param_type';
import type { Cursor, Option } from '../../__isograph/types';
import { log } from '../../log';
import type { SelectProps } from '../component';

export const TimelinePage = iso(`
  field Root.TimelinePage(pageSize: Number) @description(
    "Cleveland appears twice, as the 22nd and the 24th president."
  ) => Cell* Result* Async* {
    presidentsConnection(pageSize, Option.None) {
      edges {
        node {
          id
          TimelineRow
        }
      }
      pageInfo {
        hasNextPage
        endCursor
      }
    }
    loadMoreTerms: fn(after: Option<Cursor>) => Cell* {
      match presidentsConnection(pageSize, after) {
        Pending => {}
        Ready => match {
          Err => {}
          Ok => {
            edges {
              node {
                id
                TimelineRow
              }
            }
            pageInfo {
              hasNextPage
              endCursor
            }
          }
        }
      }
    }
  }
`)(({ data, parameters: { pageSize } }) => {
  log('constructing', `Root.TimelinePage(${pageSize})`);

  function FirstPage({ onSelect }: SelectProps) {
    const page = useCell(data);
    if (page.kind === 'Result.Err') {
      return <p className="next-page">The page did not load.</p>;
    }
    if (page.value.kind === 'Async.Pending') {
      return <p className="next-page">Loading…</p>;
    }
    return <TermList page={page.value.value} onSelect={onSelect} />;
  }

  function TermList({ page: firstPage, onSelect }: TermListProps) {
    const { loadMoreTerms } = firstPage;
    const loadPage = useCallback(
      (_first: number, after: Option<Cursor>) => {
        const [loadedPage, cleanup] = loadMoreTerms(after);
        return [
          mapCell(
            loadedPage,
            ({ presidentsConnection }) => presidentsConnection,
          ),
          cleanup,
        ] as const;
      },
      [loadMoreTerms],
    );
    const { results, latest } = useConnectionSpecPagination(
      loadPage,
      firstPage.presidentsConnection,
    );
    return (
      <>
        <ol className="timeline">
          {results.map(({ node: { id, TimelineRow } }) => (
            <li key={id}>
              <TimelineRow onSelect={onSelect} />
            </li>
          ))}
        </ol>
        <NextPage latest={latest} pageSize={pageSize} />
      </>
    );
  }

  return function TimelinePageComponent({ onSelect }: SelectProps) {
    return (
      <main>
        <h2 className="headline">Timeline</h2>
        <FirstPage onSelect={onSelect} />
      </main>
    );
  };
});

type LoadedPage = Extract<
  Extract<
    ReturnType<Root__TimelinePage__param['data']['getUnsafe']>,
    { readonly kind: 'Result.Ok' }
  >['value'],
  { readonly kind: 'Async.Ready' }
>['value'];

type TermListProps = SelectProps & { readonly page: LoadedPage };

function NextPage({
  latest,
  pageSize,
}: {
  readonly latest: UsePaginationReturnValue<unknown>['latest'];
  readonly pageSize: number;
}) {
  if (latest.kind === 'Async.Pending') {
    return <p className="next-page">Loading…</p>;
  }
  if (latest.value.kind === 'Result.Err') {
    return (
      <div className="next-page">
        <p>The page did not load.</p>
        <button
          type="button"
          className="step"
          onClick={latest.value.value.retry}
        >
          Retry
        </button>
      </div>
    );
  }
  const { fetchMore } = latest.value.value;
  return (
    fetchMore != null && <NearEnd fetchMore={fetchMore} pageSize={pageSize} />
  );
}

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
