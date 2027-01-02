import { useRef } from 'react';
import type { GithubBrowserAuth } from './useGithubBrowserAuth';

export function GithubLoginScreen({
  auth,
  onLogout,
}: {
  readonly auth: Exclude<
    GithubBrowserAuth,
    { readonly kind: 'GithubBrowserAuth.SignedIn' }
  >;
  readonly onLogout: () => void;
}) {
  const returnTo = useRef<HTMLInputElement>(null);
  return (
    <main className="github-login">
      <section
        className="github-login-panel"
        aria-labelledby="github-login-title"
      >
        <h1 className="page-heading" id="github-login-title">
          GitHub browser
        </h1>
        {auth.kind === 'GithubBrowserAuth.SignedOut' && (
          <>
            {auth.message != null && <p role="alert">{auth.message}</p>}
            <form
              action="/login"
              onSubmit={() => {
                if (returnTo.current != null)
                  returnTo.current.value = window.location.pathname;
              }}
            >
              <input type="hidden" name="returnTo" ref={returnTo} />
              <button type="submit">Log in with GitHub</button>
            </form>
          </>
        )}
        {auth.kind === 'GithubBrowserAuth.LoggingOut' && (
          <p role="status">Logging out…</p>
        )}
        {auth.kind === 'GithubBrowserAuth.LogoutFailed' && (
          <>
            <p role="alert">GitHub logout failed. Please try again.</p>
            <button type="button" onClick={onLogout}>
              Retry logout
            </button>
          </>
        )}
      </section>
    </main>
  );
}
