import type { CleanupFn } from '@isograph/disposable-types';
import { githubHref, type GithubHref } from './githubRoute';
import { handleGithubNavigationKey } from './handleGithubNavigationKey';
import type { LoadGithubPage } from './loadGithubPage';

declare const historyEntryIdBrand: unique symbol;
declare const scrollPositionBrand: unique symbol;
type ScrollPosition = number & { readonly [scrollPositionBrand]: true };
type HistoryEntryId = string & { readonly [historyEntryIdBrand]: true };

type HistoryEntry = {
  readonly id: HistoryEntryId;
  readonly href: GithubHref;
  readonly filter: string;
  readonly selectedRow: GithubHref | null;
  readonly scrollY: ScrollPosition;
};

let entryCount = 0;

function newEntry(href: GithubHref): HistoryEntry {
  const id = `${performance.timeOrigin}/${++entryCount}` as HistoryEntryId;
  return {
    id,
    href,
    filter: '',
    selectedRow: null,
    scrollY: 0 as ScrollPosition,
  };
}

function readEntry(): HistoryEntry {
  const href = githubHref(window.location.pathname);
  const entry = (
    window.history.state as { readonly github?: HistoryEntry } | null
  )?.github;
  if (entry?.href !== href) return newEntry(href);
  const stored = sessionStorage.getItem(historyEntryStorageKey(entry.id));
  const saved = stored == null ? entry : (JSON.parse(stored) as HistoryEntry);
  return {
    ...saved,
    filter: saved.filter ?? '',
    selectedRow: saved.selectedRow ?? null,
  };
}

function replaceEntry(entry: HistoryEntry) {
  window.history.replaceState({ github: entry }, '');
}

function historyEntryStorageKey(id: HistoryEntryId) {
  return `github-demo/history/${id}`;
}

type HistoryState = {
  current: HistoryEntry;
  pendingScroll: ScrollPosition | null;
  notify: (() => void) | null;
  readonly load: LoadGithubPage;
};

function getEntry(state: HistoryState) {
  return state.current;
}

function snapshotEntry(state: HistoryState) {
  return {
    ...state.current,
    scrollY: state.pendingScroll ?? (window.scrollY as ScrollPosition),
  };
}

function saveEntry(state: HistoryState) {
  replaceEntry(snapshotEntry(state));
}

function restoreScroll(mutableState: HistoryState) {
  const scrollY = mutableState.pendingScroll;
  if (scrollY == null) return false;
  window.scrollTo({ top: scrollY, behavior: 'instant' });
  if (window.scrollY + 1 < scrollY) return true;
  mutableState.pendingScroll = null;
  return false;
}

function update(mutableState: HistoryState, next: HistoryEntry) {
  mutableState.current = next;
  mutableState.notify?.();
}

function popEntry(mutableState: HistoryState) {
  const outgoing = snapshotEntry(mutableState);
  sessionStorage.setItem(
    historyEntryStorageKey(outgoing.id),
    JSON.stringify(outgoing),
  );
  const next = readEntry();
  sessionStorage.removeItem(historyEntryStorageKey(next.id));
  replaceEntry(next);
  mutableState.pendingScroll = next.scrollY;
  mutableState.load(next.href, 'open');
  update(mutableState, next);
}

function subscribe(mutableState: HistoryState, notify: () => void): CleanupFn {
  mutableState.notify = notify;
  const previous = window.history.scrollRestoration;
  window.history.scrollRestoration = 'manual';
  replaceEntry(mutableState.current);
  sessionStorage.removeItem(historyEntryStorageKey(mutableState.current.id));
  const pop = popEntry.bind(null, mutableState);
  const save = saveEntry.bind(null, mutableState);
  window.addEventListener('popstate', pop);
  window.addEventListener('pagehide', save);
  window.addEventListener('keydown', handleGithubNavigationKey);
  return unsubscribe.bind(null, mutableState, previous, pop, save);
}

function unsubscribe(
  mutableState: HistoryState,
  previous: ScrollRestoration,
  pop: EventListener,
  save: EventListener,
) {
  mutableState.notify = null;
  window.history.scrollRestoration = previous;
  window.removeEventListener('popstate', pop);
  window.removeEventListener('pagehide', save);
  window.removeEventListener('keydown', handleGithubNavigationKey);
}

function open(mutableState: HistoryState, href: GithubHref) {
  if (href === mutableState.current.href) return;
  mutableState.load(href, 'open');
  saveEntry(mutableState);
  const next = newEntry(href);
  window.history.pushState({ github: next }, '', href);
  mutableState.pendingScroll = next.scrollY;
  update(mutableState, next);
}

function setFilter(mutableState: HistoryState, filter: string) {
  if (filter !== mutableState.current.filter)
    update(mutableState, {
      ...mutableState.current,
      filter,
      selectedRow: null,
    });
}

function selectRow(mutableState: HistoryState, selectedRow: GithubHref) {
  if (selectedRow !== mutableState.current.selectedRow)
    update(mutableState, { ...mutableState.current, selectedRow });
}

function prefetch(
  state: HistoryState,
  href: GithubHref,
  trigger: 'hover' | 'focus',
) {
  if (href !== state.current.href) return state.load(href, trigger);
}

function restorePageTop(mutableState: HistoryState) {
  if (mutableState.pendingScroll === 0) restoreScroll(mutableState);
}

export function createGithubBrowserHistory(load: LoadGithubPage) {
  const current = readEntry();
  const state: HistoryState = {
    current,
    pendingScroll: current.scrollY,
    notify: null,
    load,
  };
  return {
    getEntry: getEntry.bind(null, state),
    setFilter: setFilter.bind(null, state),
    selectRow: selectRow.bind(null, state),
    subscribe: subscribe.bind(null, state),
    open: open.bind(null, state),
    prefetch: prefetch.bind(null, state),
    restoreScroll: restoreScroll.bind(null, state),
    restorePageTop: restorePageTop.bind(null, state),
  };
}
