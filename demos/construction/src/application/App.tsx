import { Suspense, useEffect, useState } from 'react';
import { iso } from '../__isograph/iso';
import { log } from '../log';
import { Log } from './Log';

// An entrypoint names a field that the app constructs. The Babel plugin
// replaces each of these calls with an import of the function that the
// compiler generated for that field. The function takes a record of the
// field's entity and then the field's arguments. It constructs the field and
// everything it selects, and returns the field's value in a pair with a
// cleanup.
const loadGalleryPage = iso(`entrypoint Query.GalleryPage`);
const loadLineagePage = iso(`entrypoint Query.LineagePage`);
const loadMountRushmorePage = iso(`entrypoint Query.MountRushmorePage`);

type Route =
  | { readonly kind: 'Gallery'; readonly number: number }
  | { readonly kind: 'Lineage'; readonly number: number }
  | { readonly kind: 'MountRushmore' };

const tabs: ReadonlyArray<{
  readonly kind: Route['kind'];
  readonly label: string;
}> = [
  { kind: 'Gallery', label: 'Gallery' },
  { kind: 'Lineage', label: 'Lineage' },
  { kind: 'MountRushmore', label: 'Mount Rushmore' },
];

// A route with the value of its entrypoint and the entrypoint's cleanup.
type LoadedRoute =
  | {
      readonly kind: 'Gallery';
      readonly number: number;
      readonly entrypoint: ReturnType<typeof loadGalleryPage>;
    }
  | {
      readonly kind: 'Lineage';
      readonly number: number;
      readonly entrypoint: ReturnType<typeof loadLineagePage>;
    }
  | {
      readonly kind: 'MountRushmore';
      readonly entrypoint: ReturnType<typeof loadMountRushmorePage>;
    };

// Constructs the entrypoint of the route, which starts its first request. The
// Query record is null. The Gallery and the Lineage declare the argument
// `number`, so their entrypoints take the number of the president on show
// after the record.
function load(route: Route): LoadedRoute {
  switch (route.kind) {
    case 'Gallery':
      return { ...route, entrypoint: loadGalleryPage(null, route.number) };
    case 'Lineage':
      return { ...route, entrypoint: loadLineagePage(null, route.number) };
    case 'MountRushmore':
      return { ...route, entrypoint: loadMountRushmorePage(null) };
  }
}

function describe(route: Route): string {
  switch (route.kind) {
    case 'Gallery':
    case 'Lineage':
      return `${route.kind}, No. ${route.number}`;
    case 'MountRushmore':
      return 'Mount Rushmore';
  }
}

// Thomas Jefferson is the third president.
const initialNumber = 3;

const initialRoute: Route = { kind: 'Gallery', number: initialNumber };

// A tab to the Gallery or the Lineage keeps the president on show. From
// Mount Rushmore, which shows no one president, it opens No. 3.
function tabRoute(kind: Route['kind'], current: Route): Route {
  switch (kind) {
    case 'MountRushmore':
      return { kind };
    case 'Gallery':
    case 'Lineage':
      return {
        kind,
        number:
          current.kind === 'MountRushmore' ? initialNumber : current.number,
      };
  }
}

// The first entry of the demo's log. `navigate` writes each later one.
log('navigating', describe(initialRoute));

const initiallyLoaded = load(initialRoute);

export function App() {
  const [loaded, setLoaded] = useState(initiallyLoaded);

  // When the next route replaces this one, the cleanup destroys every field
  // that this route's entrypoint constructed and cancels each request still
  // in flight.
  useEffect(() => loaded.entrypoint[1], [loaded]);

  const navigate = (next: Route): void => {
    log('navigating', describe(next));
    setLoaded(load(next));
  };

  const [Page] = loaded.entrypoint;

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
            {tabs.map(({ kind, label }) => (
              <button
                key={kind}
                type="button"
                className="tab"
                disabled={kind === loaded.kind}
                onClick={() => navigate(tabRoute(kind, loaded))}
              >
                {label}
              </button>
            ))}
          </nav>
          <div className="view">
            {/* A page never suspends: what it reads suspends inside
                boundaries of the page's own. */}
            <Suspense fallback={null}>
              <Page
                onSelect={(number) => navigate({ kind: 'Gallery', number })}
              />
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
