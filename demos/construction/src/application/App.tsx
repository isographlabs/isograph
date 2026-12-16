import type { ItemCleanupPair } from '@isograph/disposable-types';
import { Suspense, useLayoutEffect, useState } from 'react';
import { iso } from '../__isograph/iso';
import { log } from '../log';
import type { Component, PageProps } from './component';
import { Log } from './Log';

// An entrypoint names a field that the app constructs. The Babel plugin
// replaces each of these calls with an import of the function that the
// compiler generated for that field. The function takes a record of the
// field's entity, constructs the field and everything it selects, and
// returns the field's value in a pair with a cleanup.
const loadGalleryPage = iso(`entrypoint Presidency.GalleryPage`);
const loadLineagePage = iso(`entrypoint Presidency.LineagePage`);
const loadMountRushmorePage = iso(`entrypoint Query.MountRushmorePage`);

type View = 'Gallery' | 'Lineage' | 'Mount Rushmore';

const views: ReadonlyArray<View> = ['Gallery', 'Lineage', 'Mount Rushmore'];

// Each view constructs one entrypoint. A Presidency record is its number,
// and the Query record is null.
const constructPage: {
  readonly [V in View]: (
    number: number,
  ) => ItemCleanupPair<Component<PageProps>>;
} = {
  Gallery: (number) => loadGalleryPage(number),
  Lineage: (number) => loadLineagePage(number),
  'Mount Rushmore': () => loadMountRushmorePage(null),
};

// What the app shows: the open view and the number of the president on show.
type Showing = {
  readonly view: View;
  readonly number: number;
};

// Thomas Jefferson is the third president.
const initiallyShowing: Showing = { view: 'Gallery', number: 3 };

const describe = ({ view, number }: Showing): string =>
  view === 'Mount Rushmore' ? view : `${view}, No. ${number}`;

// The first entry of the demo's log. `navigate` writes each later one.
log('navigating', describe(initiallyShowing));

type ConstructedPage = {
  readonly showing: Showing;
  readonly Page: Component<PageProps>;
};

export function App() {
  const [showing, setShowing] = useState(initiallyShowing);
  const [constructed, setConstructed] = useState<ConstructedPage | null>(null);

  // Constructs the entrypoint of what the app shows, which starts its first
  // request. When `showing` changes, React runs the cleanup before it
  // constructs the next entrypoint. The cleanup destroys every field that the
  // entrypoint constructed and cancels each request still in flight. A layout
  // effect runs before the browser paints, so the view is never painted
  // empty between two pages.
  useLayoutEffect(() => {
    const [Page, cleanup] = constructPage[showing.view](showing.number);
    setConstructed({ showing, Page });
    return cleanup;
  }, [showing]);

  // The log entry is written here and not in the effect, so that it comes
  // before the entries that the cleanup writes.
  const navigate = (next: Showing): void => {
    if (next.view === showing.view && next.number === showing.number) {
      return;
    }
    log('navigating', describe(next));
    setShowing(next);
  };

  // In the render in which `showing` changes, `constructed` still holds the
  // page of what was shown before. That page is not rendered.
  const Page = constructed?.showing === showing ? constructed.Page : null;

  return (
    <div className="app">
      <div className="page">
        <div className="sheet">
          <header className="masthead">
            <p className="masthead-ears">
              <span>An Isograph demonstration</span>
              <a
                className="source-link"
                href="https://github.com/isographlabs/isograph/tree/i2/demos/construction/src"
                target="_blank"
                rel="noreferrer"
              >
                Source
              </a>
            </p>
            <h1 className="masthead-title">The Presidential Almanack</h1>
            <p className="masthead-tagline">
              Every fact fetched fresh, each time you turn the page
            </p>
          </header>
          <nav className="tabs">
            {views.map((view) => (
              <button
                key={view}
                type="button"
                className="tab"
                disabled={view === showing.view}
                onClick={() => navigate({ view, number: showing.number })}
              >
                {view}
              </button>
            ))}
          </nav>
          <div className="view">
            {/* A page never suspends: what it reads suspends inside
                boundaries of the page's own. */}
            <Suspense fallback={null}>
              {Page == null ? null : (
                <Page
                  selected={showing.number}
                  onSelect={(number) => navigate({ view: 'Gallery', number })}
                />
              )}
            </Suspense>
          </div>
          <footer className="colophon">
            No couriers were dispatched. Nothing on this page goes over the
            network: every request in the log is answered from a table in
            memory, after a short random delay. The portraits are in the public
            domain, and{' '}
            <a
              href="https://github.com/isographlabs/isograph/blob/i2/demos/construction/CREDITS.md"
              target="_blank"
              rel="noreferrer"
            >
              the credits
            </a>{' '}
            name their painters.
          </footer>
        </div>
      </div>
      <Log />
    </div>
  );
}
