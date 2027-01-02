import { useLayoutEffect, useMemo, useSyncExternalStore } from 'react';
import { createGithubBrowserHistory } from './githubBrowserHistory';
import type { GithubNavigation } from './GithubNavigationContext';
import type { LoadGithubPage } from './loadGithubPage';

export { GithubLink } from './GithubLink';
export {
  GithubNavigationProvider,
  useGithubNavigationContext,
} from './GithubNavigationContext';

export function useGithubNavigation(load: LoadGithubPage): GithubNavigation {
  const history = useMemo(() => createGithubBrowserHistory(load), [load]);
  const entry = useSyncExternalStore(history.subscribe, history.getEntry);
  useLayoutEffect(history.restorePageTop, [history, entry.id]);
  return {
    selectedRow: entry.selectedRow,
    filter: entry.filter,
    selectRow: history.selectRow,
    setFilter: history.setFilter,
    prefetch: history.prefetch,
    restoreScroll: history.restoreScroll,
    open: history.open,
  };
}
