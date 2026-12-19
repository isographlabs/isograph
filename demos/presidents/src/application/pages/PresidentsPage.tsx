import { Suspense, useEffect, useRef } from 'react';
import { iso } from '../../__isograph/iso';
import { useCell } from '../../cell';
import { log } from '../../log';
import type { Component } from '../component';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const PresidentsPage = iso(`
  field Root.PresidentsPage {
    presidents(10) {
      Nameplate
    }
    presidentsLink(10) {
      Nameplate
    }
  }
`)(({ data }) => {
  log('constructing', 'Root.PresidentsPage');
  return function PresidentsPageComponent() {
    const { data: later, mostRecentRequest } = useCell(data.presidentsLink);
    return (
      <main className="presidents-page">
        <h2 className="headline">All presidents</h2>
        <p className="standfirst">
          Each page of ten is a separate request, sent when the end of the list
          comes near.
        </p>
        <Suspense fallback={<PendingPage />}>
          <ReadPromiseWrapper wrapper={data.presidents}>
            {(page) => {
              switch (page.kind) {
                case 'Loaded':
                  return <Rows presidents={page.items} />;
                case 'Failed':
                  return null;
              }
            }}
          </ReadPromiseWrapper>
        </Suspense>
        <Rows presidents={later} />
        <Suspense fallback={<PendingPage />}>
          <ReadPromiseWrapper wrapper={mostRecentRequest}>
            {(page) => {
              switch (page.kind) {
                case 'Loaded':
                  return (
                    <>
                      <Rows presidents={page.items} />
                      {page.fetchMore != null && (
                        <NearEnd onNear={page.fetchMore} />
                      )}
                    </>
                  );
                case 'Failed':
                  return (
                    <div className="president-list-failed">
                      <p>The page did not load.</p>
                      <button
                        type="button"
                        className="step"
                        onClick={page.retry}
                      >
                        Retry
                      </button>
                    </div>
                  );
              }
            }}
          </ReadPromiseWrapper>
        </Suspense>
      </main>
    );
  };
});

function Rows({
  presidents,
}: {
  readonly presidents: ReadonlyArray<{ readonly Nameplate: Component<object> }>;
}) {
  return (
    <ol className="president-list">
      {presidents.map((president, index) => (
        <li key={index} className="president-list-row">
          <president.Nameplate />
        </li>
      ))}
    </ol>
  );
}

function PendingPage() {
  return <div className="president-list-pending">Loading…</div>;
}

const scrollContainerOf = (element: Element): Element | null => {
  const parent = element.parentElement;
  if (parent == null) {
    return null;
  }
  return /auto|scroll/.test(getComputedStyle(parent).overflowY)
    ? parent
    : scrollContainerOf(parent);
};

/**
 * The place of the next page. It calls `onNear` when it comes within a
 * screen of the visible part of the page.
 */
function NearEnd({ onNear }: { readonly onNear: () => void }) {
  const sentinel = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const element = sentinel.current;
    if (element == null) {
      return;
    }
    const observer = new IntersectionObserver(
      (entries) => {
        if (entries.some((entry) => entry.isIntersecting)) {
          onNear();
        }
      },
      { root: scrollContainerOf(element), rootMargin: '0px 0px 600px 0px' },
    );
    observer.observe(element);
    return () => observer.disconnect();
  }, [onNear]);
  return <div ref={sentinel} className="president-list-next" />;
}
