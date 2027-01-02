// @refresh reset
import { ParentCache } from '@isograph/disposable-types';
import { useCell } from '@isograph/react';
import { useLazyDisposableState } from '@isograph/react-disposable-state';
import { useState } from 'react';
import { GithubDestinationView } from './githubDestinationView';
import { GithubHomeDestination } from './GithubHomeDestination';
import {
  GithubLink,
  GithubNavigationProvider,
  useGithubNavigation,
} from './githubNavigation';
import {
  githubHomeHref,
  githubProfileHref,
  type GithubLogin,
} from './githubRoute';
import { openGithubBrowserSession } from './githubBrowserSession';

export function AuthenticatedGithubBrowser({
  onUnauthorized,
  onLogout,
  loginMessage,
}: {
  readonly onUnauthorized: () => void;
  readonly onLogout: () => void;
  readonly loginMessage: string | null;
}) {
  const [session] = useState(
    () => new ParentCache(() => openGithubBrowserSession(onUnauthorized)),
  );
  const {
    state: { viewer, viewerRequestFailed, pages, loadRepositories },
  } = useLazyDisposableState(session);
  const account = useCell(viewer);
  const requestFailed = useCell(viewerRequestFailed);
  const login =
    account.kind === 'Result.Ok' && account.value.kind === 'Async.Ready'
      ? (account.value.value.viewer.login as GithubLogin)
      : null;
  const navigation = useGithubNavigation(pages.load);
  const [showExplanations, setShowExplanations] = useState(
    () => localStorage.getItem('github-demo/explanations') === 'on',
  );
  const page = pages.getCurrent();
  const homeVisible = page?.href === githubHomeHref;
  return (
    <GithubNavigationProvider navigation={navigation}>
      <header className="browser-bar">
        <div>
          <GithubLink href={githubHomeHref}>GitHub browser</GithubLink>
          {login != null && (
            <GithubLink className="viewer-link" href={githubProfileHref(login)}>
              @{login}
            </GithubLink>
          )}
          <button className="browser-logout" type="button" onClick={onLogout}>
            Log out
          </button>
          <label>
            <input
              type="checkbox"
              checked={showExplanations}
              onChange={(event) => {
                const checked = event.currentTarget.checked;
                setShowExplanations(checked);
                localStorage.setItem(
                  'github-demo/explanations',
                  checked ? 'on' : 'off',
                );
              }}
            />
            Show how Isograph works
          </label>
        </div>
      </header>
      <main>
        {loginMessage != null && <p role="alert">{loginMessage}</p>}
        <GithubHomeDestination
          login={login}
          failed={
            account.kind === 'Result.Err' || (login == null && requestFailed)
          }
          visible={homeVisible}
          loadRepositories={loadRepositories}
        />
        {!homeVisible && page != null && (
          <GithubDestinationView
            page={page}
            showExplanations={showExplanations}
          />
        )}
      </main>
    </GithubNavigationProvider>
  );
}
