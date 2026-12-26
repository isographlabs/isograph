// An edit of this file mounts the page again. Fast Refresh would otherwise run
// the cleanup of the page and keep showing it.
// @refresh reset
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { useCell } from '@isograph/react';
import { brand, type ReadonlyCell } from '@isograph/runtime';
import { Suspense, useEffect, useState } from 'react';
import { iso } from '../__isograph/iso';
import type { TermNumber } from '../__isograph/types';
import {
  createKeepingEnvironment,
  environment,
  noopEnvironment,
} from '../environment';
import { log } from '../log';
import { disposeStorage, favoriteIds } from '../storage';
import type { Component, SelectProps } from './component';
import { Log } from './Log';
import { loadFavoritesPage } from './pages/FavoritesPage';

type Route =
  | { readonly kind: 'Gallery'; readonly number: TermNumber }
  | { readonly kind: 'Lineage'; readonly number: TermNumber }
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

function load(
  route: Route,
): ItemCleanupPair<ReadonlyCell<Component<SelectProps>>> {
  const current = environment.getUnsafe();
  switch (route.kind) {
    case 'Gallery':
      return iso(`fn(termNumber: TermNumber) => GalleryPage(termNumber)`)(
        current,
        route.number,
      );
    case 'Lineage':
      return iso(`fn(termNumber: TermNumber) => LineagePage(termNumber)`)(
        current,
        route.number,
      );
    case 'MountRushmore':
      return iso(`fn() => MountRushmorePage`)(current);
    case 'Favorites':
      return loadFavoritesPage(current, favoriteIds());
    case 'Timeline':
      return iso(`fn(pageSize: Number) => TimelinePage(pageSize)`)(current, 10);
  }
}

function describe(route: Route): string {
  switch (route.kind) {
    case 'Gallery':
    case 'Lineage':
      return `${route.kind}, No. ${route.number}`;
    case 'MountRushmore':
      return 'Mount Rushmore';
    case 'Favorites':
    case 'Timeline':
      return route.kind;
  }
}

const initialNumber = brand<TermNumber>(3);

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
  const [start, segment = '', number, ...rest] = hash.split('/');
  const kind = kindOfSegment.get(segment);
  if (start !== '#' || kind == null || rest.length > 0) {
    return initialRoute;
  }
  switch (kind) {
    case 'Gallery':
    case 'Lineage': {
      if (number == null || !/^[1-9][0-9]*$/.test(number)) {
        return initialRoute;
      }
      const parsed = Number(number);
      return Number.isSafeInteger(parsed)
        ? { kind, number: brand<TermNumber>(parsed) }
        : initialRoute;
    }
    case 'MountRushmore':
    case 'Favorites':
    case 'Timeline':
      return number == null ? { kind } : initialRoute;
  }
}

function numberOf(route: Route): TermNumber {
  switch (route.kind) {
    case 'Gallery':
    case 'Lineage':
      return route.number;
    case 'MountRushmore':
    case 'Favorites':
    case 'Timeline':
      return initialNumber;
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
        number: numberOf(current),
      };
  }
}

function loadAddress() {
  const route = routeOf(window.location.hash);
  log('navigating', describe(route));
  const [page, cleanup] = load(route);
  return { route, page, cleanup };
}

const initiallyLoaded = loadAddress();

// The old store would return values that the code before the edit constructed.
import.meta.hot?.dispose(() => {
  if (environment.getUnsafe() !== noopEnvironment) {
    environment.set(createKeepingEnvironment());
  }
});

export function App() {
  const [{ route, page, cleanup }, setLoaded] = useState(initiallyLoaded);
  const Page = useCell(page);

  useEffect(() => disposeStorage, []);

  // When the next route replaces this one, the cleanup ends the use of every
  // field on this page. The store decides when an unused field is destroyed,
  // which cancels its request if it is still in flight.
  useEffect(() => cleanup, [cleanup]);

  useEffect(() => {
    const onHashChange = (): void => setLoaded(loadAddress());
    window.addEventListener('hashchange', onHashChange);
    return () => window.removeEventListener('hashchange', onHashChange);
  }, []);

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
                onSelect={(termNumber) =>
                  navigate({ kind: 'Gallery', number: termNumber })
                }
              />
            </Suspense>
          </div>
        </div>
      </div>
      <Log />
    </div>
  );
}
