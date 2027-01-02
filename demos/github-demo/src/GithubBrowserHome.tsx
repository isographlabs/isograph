import type { LoadGithubRepositoryPage } from './data/githubRepositoryListPage';
import { GithubHomeRepositories } from './GithubHomeRepositories';
import { GithubLink } from './githubNavigation';
import { githubProfileHref, type GithubLogin } from './githubRoute';
import './githubBrowserHome.css';

export function GithubBrowserHome({
  login,
  loadRepositories,
}: {
  readonly login: GithubLogin;
  readonly loadRepositories: LoadGithubRepositoryPage;
}) {
  return (
    <div className="github-home">
      <h1 className="page-heading">Your repositories</h1>
      <GithubLink
        className="github-home-profile"
        href={githubProfileHref(login)}
      >
        <span className="github-home-profile-label">
          <span>Your profile</span>
          <span>@{login}</span>
        </span>
        <span aria-hidden="true">→</span>
      </GithubLink>
      <div className="github-home-repositories">
        <GithubHomeRepositories load={loadRepositories} />
      </div>
    </div>
  );
}
