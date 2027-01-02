import { AuthenticatedGithubBrowser } from './AuthenticatedGithubBrowser';
import { GithubLoginScreen } from './GithubLoginScreen';
import { useGithubBrowserAuth } from './useGithubBrowserAuth';
import './githubBrowserAuth.css';

export function GithubBrowserApp() {
  const { auth, loginMessage, expireSession, logOut } = useGithubBrowserAuth();
  if (auth.kind === 'GithubBrowserAuth.SignedIn') {
    return (
      <AuthenticatedGithubBrowser
        onUnauthorized={expireSession}
        onLogout={logOut}
        loginMessage={loginMessage}
      />
    );
  }
  return <GithubLoginScreen auth={auth} onLogout={logOut} />;
}
