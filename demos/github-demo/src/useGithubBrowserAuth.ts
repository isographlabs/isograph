import { useCell } from '@isograph/react';
import { createCell } from '@isograph/runtime';
import { useLayoutEffect, useState } from 'react';
import {
  hasGithubLoginHint,
  logoutGithubSession,
  readGithubLoginMessage,
} from './githubLogin';
import { githubHomeHref } from './githubRoute';

export type GithubBrowserAuth =
  | { readonly kind: 'GithubBrowserAuth.SignedIn' }
  | {
      readonly kind: 'GithubBrowserAuth.SignedOut';
      readonly message: string | null;
    }
  | { readonly kind: 'GithubBrowserAuth.LoggingOut' }
  | { readonly kind: 'GithubBrowserAuth.LogoutFailed' };

export function useGithubBrowserAuth() {
  const [loginMessage] = useState(readGithubLoginMessage);
  const [authCell] = useState(() =>
    createCell<GithubBrowserAuth>(
      hasGithubLoginHint()
        ? { kind: 'GithubBrowserAuth.SignedIn' }
        : { kind: 'GithubBrowserAuth.SignedOut', message: loginMessage },
    ),
  );
  const auth = useCell(authCell);

  useLayoutEffect(() => {
    if (loginMessage != null)
      window.history.replaceState(
        window.history.state,
        '',
        window.location.pathname + window.location.search,
      );
  }, [loginMessage]);

  function expireSession() {
    if (authCell.getUnsafe().kind !== 'GithubBrowserAuth.SignedIn') return;
    authCell.set({
      kind: 'GithubBrowserAuth.SignedOut',
      message: 'Your GitHub login has expired. Please log in again.',
    });
  }

  async function logOut() {
    authCell.set({ kind: 'GithubBrowserAuth.LoggingOut' });
    if (!(await logoutGithubSession())) {
      authCell.set({ kind: 'GithubBrowserAuth.LogoutFailed' });
      return;
    }
    window.history.replaceState(null, '', githubHomeHref);
    authCell.set({ kind: 'GithubBrowserAuth.SignedOut', message: null });
  }

  return { auth, loginMessage, expireSession, logOut };
}
