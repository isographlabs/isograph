import { githubRepositoryHref, type parseGithubRoute } from './githubRoute';
import { GithubLink } from './githubNavigation';
export function UnavailablePage({
  route,
}: {
  readonly route: ReturnType<typeof parseGithubRoute>;
}) {
  const root = route?.kind === 'GithubRoute.Home';
  const title = root
    ? 'GitHub browser'
    : route?.kind === 'GithubRoute.Issues'
      ? 'Issues'
      : route?.kind === 'GithubRoute.Pulls'
        ? 'Pull requests'
        : route?.kind === 'GithubRoute.People'
          ? 'People'
          : 'Page unavailable';
  return (
    <>
      <header className="page-header">
        {route != null && 'owner' in route && (
          <nav className="breadcrumbs" aria-label="Breadcrumb">
            <GithubLink href={githubRepositoryHref(route.owner, route.name)}>
              {route.owner}/{route.name}
            </GithubLink>
          </nav>
        )}
        <h1 className="page-heading">{title}</h1>
      </header>
      {!root && (
        <p className="empty-state">This page is unavailable in the browser.</p>
      )}
    </>
  );
}
