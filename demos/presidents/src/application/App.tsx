import { Suspense, useEffect, useState } from 'react';
import { iso } from '../__isograph/iso';
import { log } from '../log';
import { Log } from './Log';

const loadGalleryPage = iso(`entrypoint Root.GalleryPage`);
const loadLineagePage = iso(`entrypoint Root.LineagePage`);
const loadMountRushmorePage = iso(`entrypoint Root.MountRushmorePage`);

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

const initialNumber = 3;

const initialRoute: Route = { kind: 'Gallery', number: initialNumber };

// GitHub Pages serves the page at one path only, so the route is in the
// fragment.
function pathOf(route: Route): string {
  switch (route.kind) {
    case 'Gallery':
      return `#/gallery/${route.number}`;
    case 'Lineage':
      return `#/lineage/${route.number}`;
    case 'MountRushmore':
      return '#/mount-rushmore';
  }
}

const kindOfSegment: ReadonlyMap<string, Route['kind']> = new Map([
  ['gallery', 'Gallery'],
  ['lineage', 'Lineage'],
  ['mount-rushmore', 'MountRushmore'],
]);

function routeOf(hash: string): Route {
  const [start, segment = '', number, ...rest] = hash.split('/');
  const kind = kindOfSegment.get(segment);
  if (start !== '#' || kind == null || rest.length > 0) {
    return initialRoute;
  }
  switch (kind) {
    case 'Gallery':
    case 'Lineage':
      return number != null && /^[1-9][0-9]*$/.test(number)
        ? { kind, number: Number(number) }
        : initialRoute;
    case 'MountRushmore':
      return number == null ? { kind } : initialRoute;
  }
}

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

function loadAddress(): LoadedRoute {
  const route = routeOf(window.location.hash);
  log('navigating', describe(route));
  return load(route);
}

const initiallyLoaded = loadAddress();

export function App() {
  const [loaded, setLoaded] = useState(initiallyLoaded);

  // When the next route replaces this one, the cleanup destroys every field
  // that this route's entrypoint constructed and cancels each request still
  // in flight.
  useEffect(() => loaded.entrypoint[1], [loaded]);

  useEffect(() => {
    const onHashChange = (): void => setLoaded(loadAddress());
    window.addEventListener('hashchange', onHashChange);
    return () => window.removeEventListener('hashchange', onHashChange);
  }, []);

  const navigate = (next: Route): void => {
    window.location.hash = pathOf(next);
  };

  const [Page] = loaded.entrypoint;

  return (
    <div className="app">
      <div className="page">
        <div className="sheet">
          <header className="masthead">
            <p className="masthead-ears">
              <span>Isograph demo</span>
              <a
                className="source-link"
                href="https://github.com/isographlabs/isograph/tree/i2/demos/presidents/src"
                target="_blank"
                rel="noreferrer"
              >
                Source
              </a>
            </p>
            <h1 className="masthead-title">Presidents</h1>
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
            Nothing goes over the network. Each request is answered from a table
            in memory after a random delay. The portraits are in the public
            domain; see{' '}
            <a
              href="https://github.com/isographlabs/isograph/blob/i2/demos/presidents/CREDITS.md"
              target="_blank"
              rel="noreferrer"
            >
              the credits
            </a>
            .
          </footer>
        </div>
      </div>
      <Log />
    </div>
  );
}
