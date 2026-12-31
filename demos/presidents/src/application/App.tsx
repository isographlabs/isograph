// An edit of this file mounts the page again. Fast Refresh would otherwise run
// the cleanup of the page and keep showing it.
// @refresh reset
import { Suspense, useEffect } from 'react';
import { useCell } from '@isograph/react';
import { brand } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import { createGraphQLStore } from '../__isograph/plugins/graphql/store';
import { voice } from '../__isograph/plugins/test/voice';
import type { TermId } from '../__isograph/types';
import { createCell } from '../data-layer/cell';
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
  | { readonly kind: 'VicePresidents' }
  | { readonly kind: 'Timeline' };

const tabs: {
  readonly [Kind in Route['kind']]: {
    readonly label: string;
    readonly segment: string;
  };
} = {
  Gallery: { label: 'Gallery', segment: 'gallery' },
  Lineage: { label: 'Lineage', segment: 'lineage' },
  MountRushmore: { label: 'Mount Rushmore', segment: 'mount-rushmore' },
  Favorites: { label: 'Favorites', segment: 'favorites' },
  VicePresidents: { label: 'Vice presidents', segment: 'vice-presidents' },
  Timeline: { label: 'Timeline', segment: 'timeline' },
};

const kinds = Object.keys(tabs) as ReadonlyArray<Route['kind']>;

// The plugin does not send requests yet, so these writes stand in for a
// response.
const graphqlStore = createGraphQLStore();
graphqlStore
  .cell('Query', null, 'vicePresidentCount', { until: 1805 })
  .write(3);
graphqlStore.cell('Query', null, 'vicePresidents', {}).write(['1', '2', '3']);
graphqlStore.cell('Query', null, 'firstVicePresident', {}).write('1');
graphqlStore.cell('Query', null, 'vicePresident', { id: '3' }).write('3');
graphqlStore.cell('VicePresident', '1', 'name', {}).write('John Adams');
graphqlStore.cell('VicePresident', '1', 'nickname', {}).write('His Rotundity');
graphqlStore.cell('VicePresident', '2', 'name', {}).write('Thomas Jefferson');
graphqlStore.cell('VicePresident', '2', 'nickname', {}).write('Long Tom');
graphqlStore.cell('VicePresident', '3', 'name', {}).write('Aaron Burr');
graphqlStore.cell('VicePresident', '3', 'nickname', {}).write(null);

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
      return iso(`fn() => MountRushmorePage`)({ cache, voice });
    case 'Favorites':
      return loadFavoritesPage(cache, favoriteIds());
    case 'VicePresidents':
      return iso(`
        fn(id: String) => VicePresidentsPage(id)
      `)({ graphqlStore }, '3');
    case 'Timeline':
      return iso(`
        fn(pageSize: Number) => TimelinePage(pageSize)
      `)({ cache }, 10);
  }
}

function termIdOf(route: Route): TermId | null {
  switch (route.kind) {
    case 'Gallery':
    case 'Lineage':
      return route.termId;
    case 'MountRushmore':
    case 'Favorites':
    case 'VicePresidents':
    case 'Timeline':
      return null;
  }
}

function describe(route: Route): string {
  const { label } = tabs[route.kind];
  const termId = termIdOf(route);
  return termId == null ? label : `${label}, No. ${termId}`;
}

const initialTermId = brand<TermId>(3);

const initialRoute: Route = { kind: 'Gallery', termId: initialTermId };

// GitHub Pages serves the page at one path only, so the route is in the
// fragment.
function pathOf(route: Route): string {
  const { segment } = tabs[route.kind];
  const termId = termIdOf(route);
  return termId == null ? `#/${segment}` : `#/${segment}/${termId}`;
}

function routeOf(hash: string): Route {
  const [start, segment, termId, ...rest] = hash.split('/');
  const kind = kinds.find((candidate) => tabs[candidate].segment === segment);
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
    case 'VicePresidents':
    case 'Timeline':
      return termId == null ? { kind } : initialRoute;
  }
}

function tabRoute(kind: Route['kind'], current: Route): Route {
  switch (kind) {
    case 'MountRushmore':
    case 'Favorites':
    case 'VicePresidents':
    case 'Timeline':
      return { kind };
    case 'Gallery':
    case 'Lineage':
      return { kind, termId: termIdOf(current) ?? initialTermId };
  }
}

const nextCache = createCell(noCache);

function loadAddress() {
  const route = routeOf(window.location.hash);
  log('navigating', describe(route));
  const [Page, cleanup] = load(route, nextCache.getUnsafe());
  return { route, Page, cleanup };
}

const loaded = createCell(loadAddress());

// An assignment replaces the listener when Fast Refresh runs this file again.
window.onhashchange = () => loaded.set(loadAddress());

export function App() {
  const { route, Page, cleanup } = useCell(loaded);

  // When the next route replaces this one, the cleanup destroys every field
  // that this route's function constructed and cancels each request still
  // in flight.
  useEffect(() => cleanup, [cleanup]);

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
            {kinds.map((kind) => (
              <button
                key={kind}
                type="button"
                className="tab"
                disabled={kind === route.kind}
                onClick={() => navigate(tabRoute(kind, route))}
              >
                {tabs[kind].label}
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
      <Log setNextCache={nextCache.set} />
    </div>
  );
}
