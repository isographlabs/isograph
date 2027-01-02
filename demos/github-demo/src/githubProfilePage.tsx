import { Explanation } from './githubExplanation';
import type { GithubViewData, GithubExplanation } from './githubViewData';
export function GithubProfilePage({
  data,
  profileExplanation,
}: {
  readonly data: Extract<
    GithubViewData,
    { readonly kind: 'GithubViewData.Profile' }
  >;
  readonly profileExplanation?: GithubExplanation;
}) {
  const { user } = data;
  const name = user?.name;
  const hasName = name != null && name !== '';
  return (
    <>
      <header className="page-header">
        <div className="profile-header">
          <div>
            <h1 className="page-heading">
              {hasName ? name : `@${data.login}`}
            </h1>
            {hasName && <p className="page-description">@{data.login}</p>}
            {user?.bio != null && user.bio !== '' && (
              <p className="page-description">{user.bio}</p>
            )}
            <div className="row-meta">
              {user?.url != null && <a href={user.url}>Open on GitHub</a>}
            </div>
          </div>
        </div>
        {hasName && profileExplanation != null && (
          <Explanation
            heading="Where did this name come from?"
            explanation={profileExplanation}
          />
        )}
      </header>
    </>
  );
}
