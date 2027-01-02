import { useCell } from '@isograph/react';
import type { ProfilePage, Presentation } from './githubDestinationTypes';
import {
  projectProfileRepositories,
  type GithubProfileSelection,
} from './data/githubProfile';
import { GithubRepositoryPages } from './GithubRepositoryPages';
import type { GithubLogin } from './githubRoute';
import type { GithubUrl } from './githubViewScalars';
import { GithubViews } from './githubViews';
import { readResult } from './githubRequestResult';
import { generatedRequests } from './githubRequestSources';
export function ProfileDestination({
  destination,
  login,
  presentation,
}: {
  readonly destination: ProfilePage;
  readonly login: GithubLogin;
  readonly presentation: Presentation;
}) {
  const { data, error, loading } = readResult(useCell(destination.result[0]));
  const user = data?.user.Some;
  if (data != null && user != null) {
    const repositories = projectProfileRepositories(data);
    return (
      <>
        <ProfileFields user={user} presentation={presentation} />
        {repositories != null && (
          <section aria-labelledby="github-profile-repositories">
            <h2 id="github-profile-repositories">Repositories</h2>
            <GithubRepositoryPages
              key={user.id}
              firstPage={repositories}
              loadRepositories={destination.loadRepositories}
            />
          </section>
        )}
      </>
    );
  }
  return (
    <GithubViews
      showExplanations={presentation.showExplanations}
      requestFailed={presentation.requestFailed}
      loading={loading}
      error={data != null ? 'GitHub could not find this user.' : error}
      data={{ kind: 'GithubViewData.Profile', login }}
    />
  );
}

function ProfileFields({
  user,
  presentation,
}: {
  readonly user: NonNullable<GithubProfileSelection['user']['Some']>;
  readonly presentation: Presentation;
}) {
  const name = readResult(useCell(user.profileName));
  const bio = readResult(useCell(user.profileBio));
  const { id } = user;
  const login = user.login as GithubLogin;
  const profileExplanation = {
    text: `The generated request selects id and name together. The GraphQL plugin writes name to the normalized User record with ID ${id}. ProfileName selects that field from the stored record, and this view reads its cell with useCell.`,
    sources: [
      {
        href: new URL('./data/githubProfile.ts', import.meta.url),
        label: 'Download the profile selection',
        excerpt: 'field User.ProfileName => Cell* Result* Async* { name }',
        download: true,
      },
      {
        href: generatedRequests['GithubDestination.Profile'],
        label: 'Download the generated GraphQL request',
        excerpt: 'user__v0: user(login: $v0) { id bio login name',
        download: true,
      },
      {
        href: new URL(
          './__isograph/entities/User/fields/ProfileName/param_type.ts',
          import.meta.url,
        ),
        label: 'Download the generated TypeScript for ProfileName',
        excerpt:
          'readonly data: ReadonlyCell<Result<Async<{ readonly name: Option<string> }>>>;',
        download: true,
      },
    ],
  };
  return (
    <GithubViews
      {...presentation}
      loading={name.loading === true || bio.loading === true}
      error={name.error ?? bio.error}
      intentExplanation={
        name.data == null ? undefined : presentation.intentExplanation
      }
      profileExplanation={profileExplanation}
      data={{
        kind: 'GithubViewData.Profile',
        login,
        user: {
          name: name.data?.name.value,
          bio: bio.data?.bio.value,
          url: `https://github.com/${login}` as GithubUrl,
        },
      }}
    />
  );
}
