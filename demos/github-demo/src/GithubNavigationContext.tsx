import type { CleanupFn } from '@isograph/disposable-types';
import { createContext, useContext, type ReactNode } from 'react';
import type { GithubHref } from './githubRoute';
import type { GithubNavigationTrigger } from './loadGithubPage';

export type GithubNavigation = {
  readonly filter: string;
  readonly selectedRow: GithubHref | null;
  readonly setFilter: (filter: string) => void;
  readonly selectRow: (row: GithubHref) => void;
  readonly restoreScroll: () => boolean;
  readonly open: (href: GithubHref) => void;
  readonly prefetch: (
    href: GithubHref,
    trigger: Exclude<GithubNavigationTrigger, 'open'>,
  ) => CleanupFn | undefined;
};

const GithubNavigationContext = createContext<GithubNavigation | null>(null);

export function GithubNavigationProvider({
  navigation,
  children,
}: {
  readonly navigation: GithubNavigation;
  readonly children: ReactNode;
}) {
  return (
    <GithubNavigationContext.Provider value={navigation}>
      {children}
    </GithubNavigationContext.Provider>
  );
}

export function useGithubNavigationContext(): GithubNavigation {
  const navigation = useContext(GithubNavigationContext);
  if (navigation == null) {
    throw new Error('GitHub navigation has no provider.');
  }
  return navigation;
}
