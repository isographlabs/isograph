// An edit of this file mounts the page again. Fast Refresh would otherwise run
// the cleanup of the page and keep showing it.
// @refresh reset
import { Suspense, useEffect, useState } from 'react';
import { brand } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type { TermId } from '../__isograph/types';
import { noCache, type ResponseCache } from '../data-layer/fetchCache';
import { log } from '../log';
import { favoriteIds } from '../storage';
import { Log } from './Log';
import { loadFavoritesPage } from './pages/FavoritesPage';

type Route =
  | { readonly kind: 'Gallery'; readonly termId: TermId }
  | { readonly kind: 'Lineage'; readonly termId: TermId }
  | { readonly kind: 'MountRushmore' }
  | { readonly kind: 'Favorites' }
  | { readonly kind: 'Timeline' };

const tabs: ReadonlyArray<{
  readonly kind: Route['kind'];
  readonly label: string;
}> = [
  { kind: 'Gallery', label: 'Gallery' },
  { kind: 'Lineage', label: 'Lineage' },
  { kind: 'MountRushmore', label: 'Mount Rushmore' },
  { kind: 'Favorites', label: 'Favorites' },
  { kind: 'Timeline', label: 'Timeline' },
];

function load(route: Route, cache: ResponseCache) {
  switch (route.kind) {
    case 'Gallery':
      return iso(`
        fn(termId: TermId) => GalleryPage(termId)
      `)({ cache }, route.termId);
    case 'Lineage':
      return iso(`
        fn(termId: TermId) => LineagePage(termId)
      `)({ cache }, route.termId);
    case 'MountRushmore':
      return iso(`fn() => MountRushmorePage`)({ cache });
    case 'Favorites':
      return loadFavoritesPage(cache, favoriteIds());
    case 'Timeline':
      return iso(`
        fn(pageSize: Number) => TimelinePage(pageSize)
      `)({ cache }, 10);
  }
}

function describe(route: Route): string {
  switch (route.kind) {
    case 'Gallery':
    case 'Lineage':
      return `${route.kind}, No. ${route.termId}`;
    case 'MountRushmore':
      return 'Mount Rushmore';
    case 'Favorites':
    case 'Timeline':
      return route.kind;
  }
}

const initialTermId = brand<TermId>(3);

const initialRoute: Route = { kind: 'Gallery', termId: initialTermId };

// GitHub Pages serves the page at one path only, so the route is in the
// fragment.
function pathOf(route: Route): string {
  switch (route.kind) {
    case 'Gallery':
      return `#/gallery/${route.termId}`;
    case 'Lineage':
      return `#/lineage/${route.termId}`;
    case 'MountRushmore':
      return '#/mount-rushmore';
    case 'Favorites':
      return '#/favorites';
    case 'Timeline':
      return '#/timeline';
  }
}

const kindOfSegment: ReadonlyMap<string, Route['kind']> = new Map([
  ['gallery', 'Gallery'],
  ['lineage', 'Lineage'],
  ['mount-rushmore', 'MountRushmore'],
  ['favorites', 'Favorites'],
  ['timeline', 'Timeline'],
]);

function routeOf(hash: string): Route {
  const [start, segment = '', termId, ...rest] = hash.split('/');
  const kind = kindOfSegment.get(segment);
  if (start !== '#' || kind == null || rest.length > 0) {
    return initialRoute;
  }
  switch (kind) {
    case 'Gallery':
    case 'Lineage': {
      if (termId == null || !/^[1-9][0-9]*$/.test(termId)) {
        return initialRoute;
      }
      const parsed = Number(termId);
      return Number.isSafeInteger(parsed)
        ? { kind, termId: brand<TermId>(parsed) }
        : initialRoute;
    }
    case 'MountRushmore':
    case 'Favorites':
    case 'Timeline':
      return termId == null ? { kind } : initialRoute;
  }
}

function termIdOf(route: Route): TermId {
  switch (route.kind) {
    case 'Gallery':
    case 'Lineage':
      return route.termId;
    case 'MountRushmore':
    case 'Favorites':
    case 'Timeline':
      return initialTermId;
  }
}

function tabRoute(kind: Route['kind'], current: Route): Route {
  switch (kind) {
    case 'MountRushmore':
    case 'Favorites':
    case 'Timeline':
      return { kind };
    case 'Gallery':
    case 'Lineage':
      return {
        kind,
        termId: termIdOf(current),
      };
  }
}

function loadAddress(cache: ResponseCache) {
  const route = routeOf(window.location.hash);
  log('navigating', describe(route));
  const [Page, cleanup] = load(route, cache);
  return { route, Page, cleanup };
}

const initiallyLoaded = loadAddress(noCache);

export function App() {
  const [{ route, Page, cleanup }, setLoaded] = useState(initiallyLoaded);
  const [nextCache, setNextCache] = useState(noCache);

  // When the next route replaces this one, the cleanup destroys every field
  // that this route's function constructed and cancels each request still
  // in flight.
  useEffect(() => cleanup, [cleanup]);

  useEffect(() => {
    const onHashChange = (): void => setLoaded(loadAddress(nextCache));
    window.addEventListener('hashchange', onHashChange);
    return () => window.removeEventListener('hashchange', onHashChange);
  }, [nextCache]);

  const navigate = (next: Route): void => {
    window.location.hash = pathOf(next);
  };

  return (
    <div className="app">
      <div className="page">
        <div className="sheet">
          <header className="masthead">
            <p className="masthead-ears">
              <span>Isograph demo</span>
              <span className="masthead-links">
                <a
                  className="source-link"
                  href="https://github.com/isographlabs/isograph/blob/i2/demos/presidents/CREDITS.md"
                  target="_blank"
                  rel="noreferrer"
                >
                  Credits
                </a>
                <a
                  className="source-link"
                  href="https://github.com/isographlabs/isograph/tree/i2/demos/presidents/src"
                  target="_blank"
                  rel="noreferrer"
                >
                  Source
                </a>
              </span>
            </p>
            <h1 className="masthead-title">Presidents</h1>
          </header>
          <nav className="tabs">
            {tabs.map(({ kind, label }) => (
              <button
                key={kind}
                type="button"
                className="tab"
                disabled={kind === route.kind}
                onClick={() => navigate(tabRoute(kind, route))}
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
                onSelect={(termId) => navigate({ kind: 'Gallery', termId })}
              />
            </Suspense>
          </div>
        </div>
      </div>
      <Log nextCache={nextCache} setNextCache={setNextCache} />
    </div>
  );
}
