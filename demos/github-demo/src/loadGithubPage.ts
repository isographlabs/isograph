import type { CleanupFn } from '@isograph/disposable-types';
import type { createGithubLoader } from './data/loadGithubDestination';
import type { GithubHref } from './githubRoute';

export type GithubNavigationTrigger = 'hover' | 'focus' | 'open';
export type LoadGithubPage = (
  href: GithubHref,
  trigger: GithubNavigationTrigger,
) => CleanupFn | undefined;

type LoadDestination = ReturnType<typeof createGithubLoader>;

export type GithubPage = {
  readonly href: GithubHref;
  readonly trigger: GithubNavigationTrigger;
  readonly destination: ReturnType<LoadDestination>;
};

type GithubPageLoader = {
  readonly getCurrent: () => GithubPage | undefined;
  readonly load: LoadGithubPage;
  readonly cleanup: CleanupFn;
};

function release(page: GithubPage | undefined) {
  const destination = page?.destination;
  if (
    destination != null &&
    destination.kind !== 'GithubDestination.Unavailable'
  )
    destination.result[1]();
}

type PendingPage = {
  readonly page: GithubPage;
  readonly intents: Set<symbol>;
};

type PageState = {
  readonly loadDestination: LoadDestination;
  readonly pending: Map<GithubHref, PendingPage>;
  active: GithubPage | undefined;
};

function getCurrent(state: PageState) {
  return state.active;
}

function releaseIntent(
  mutableState: PageState,
  href: GithubHref,
  intent: symbol,
) {
  const pending = mutableState.pending.get(href);
  if (
    pending == null ||
    !pending.intents.delete(intent) ||
    pending.intents.size !== 0
  )
    return;
  mutableState.pending.delete(href);
  release(pending.page);
}

function releasePending(mutableState: PageState) {
  const remaining = Array.from(mutableState.pending.values());
  mutableState.pending.clear();
  for (const { page } of remaining) release(page);
}

function load(
  mutableState: PageState,
  href: GithubHref,
  trigger: GithubNavigationTrigger,
) {
  const { active, loadDestination } = mutableState;
  if (active == null || href === active.href) return;
  let pending = mutableState.pending.get(href);
  if (trigger !== 'open') {
    if (pending == null) {
      const destination = loadDestination(href);
      if (destination.kind === 'GithubDestination.Unavailable') return;
      pending = { page: { href, trigger, destination }, intents: new Set() };
      mutableState.pending.set(href, pending);
    }
    const intent = Symbol();
    pending.intents.add(intent);
    return releaseIntent.bind(null, mutableState, href, intent);
  }

  mutableState.active = pending?.page ?? {
    href,
    trigger,
    destination: loadDestination(href),
  };
  mutableState.pending.delete(href);
  releasePending(mutableState);
  release(active);
}

function cleanup(mutableState: PageState) {
  const { active } = mutableState;
  mutableState.active = undefined;
  releasePending(mutableState);
  release(active);
}

export function createGithubPageLoader(
  loadDestination: LoadDestination,
  initialHref: GithubHref,
): GithubPageLoader {
  const state: PageState = {
    loadDestination,
    pending: new Map(),
    active: {
      href: initialHref,
      trigger: 'open',
      destination: loadDestination(initialHref),
    },
  };
  return {
    getCurrent: getCurrent.bind(null, state),
    load: load.bind(null, state),
    cleanup: cleanup.bind(null, state),
  };
}
