import {
  useCell,
  useConnectionSpecPagination,
  type UsePaginationReturnValue,
} from '@isograph/react';
import { mapCell } from '@isograph/runtime';
import { type JSX, useCallback, useEffect, useRef } from 'react';
import { iso } from '../../__isograph/iso';
import type { Cursor, Option, TermId } from '../../__isograph/types';
import { log } from '../../log';
import type { SelectProps } from '../component';

export const TimelinePage = iso(`
  field Root.TimelinePage(pageSize: Number) @description(
    "Cleveland appears twice, as the 22nd and the 24th president."
  ) => {
    firstPage: Cell* Async* Result* {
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
    const firstPage = useCell(data.firstPage);
    if (firstPage.kind === 'Async.Pending') {
      return <p className="next-page">Loading…</p>;
    }
    if (firstPage.value.kind === 'Result.Err') {
      return <p className="next-page">The page did not load.</p>;
    }
    return (
      <TermList
        firstPage={firstPage.value.value.presidentsConnection}
        onSelect={onSelect}
      />
    );
  }

  function TermList({ firstPage, onSelect }: TermListProps) {
    const { loadMoreTerms } = data;
    const loadPage = useCallback(
      (_first: number, after: Option<Cursor>) => {
        const [page, cleanup] = loadMoreTerms(after);
        return [
          mapCell(page, ({ presidentsConnection }) => presidentsConnection),
          cleanup,
        ] as const;
      },
      [loadMoreTerms],
    );
    const { results, latest } = useConnectionSpecPagination(
      loadPage,
      firstPage,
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

type TermListProps = SelectProps & {
  readonly firstPage: {
    readonly edges: ReadonlyArray<{
      readonly node: {
        readonly id: TermId;
        readonly TimelineRow: (props: SelectProps) => JSX.Element;
      };
    }>;
    readonly pageInfo: {
      readonly hasNextPage: boolean;
      readonly endCursor: Option<Cursor>;
    };
  };
};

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
