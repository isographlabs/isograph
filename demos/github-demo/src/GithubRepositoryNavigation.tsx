import { GithubLink } from './GithubLink';
import {
  githubFullNameHref,
  githubHref,
  type GithubNameWithOwner,
} from './githubRoute';

type RepositorySection = 'overview' | 'pulls' | 'people';

export function GithubRepositoryNavigation({
  nameWithOwner,
  current,
}: {
  readonly nameWithOwner: GithubNameWithOwner;
  readonly current: RepositorySection;
}) {
  const base = githubFullNameHref(nameWithOwner);
  return (
    <nav className="repository-navigation" aria-label="Repository">
      <GithubLink
        href={base}
        aria-current={current === 'overview' ? 'page' : undefined}
      >
        Overview
      </GithubLink>
      <GithubLink
        href={githubHref(`${base}/pulls`)}
        aria-current={current === 'pulls' ? 'page' : undefined}
      >
        Pull requests
      </GithubLink>
      <GithubLink
        href={githubHref(`${base}/people`)}
        aria-current={current === 'people' ? 'page' : undefined}
      >
        People
      </GithubLink>
    </nav>
  );
}
