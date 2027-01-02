import { iso } from '../__isograph/iso';
import type { Root__Profile__param } from '../__isograph/entities/Root/fields/Profile/param_type';
import { projectGithubRepositoryListPage } from './githubRepositoryListPage';
import { githubSelectedData } from './githubSelectedData';

export const ProfileName = iso(
  `
    field User.ProfileName => Cell* Result* Async* {
      name
    }
  `,
)(githubSelectedData);

export const ProfileBio = iso(
  `
    field User.ProfileBio => Cell* Result* Async* {
      bio
    }
  `,
)(githubSelectedData);

export const Profile = iso(`
  field Root.Profile(
    login: String
    after: Option<String>
  ) => Cell* Result* Async* {
    user(login) {
      when Some {
        id
        login
        profileName: ProfileName
        profileBio: ProfileBio
        repositories(
          Option.None
          after
          Option.None
          Option.Some(18)
          Option.None
          Option.None
          Option.None
          Option.None
          Option.None
          Option.Some(
            RepositoryOrder {
              direction: OrderDirection.DESC
              field: RepositoryOrderField.PUSHED_AT
            }
          )
          Option.Some([Option.Some(RepositoryAffiliation.OWNER)])
          Option.None
          Option.None
        ) {
          nodes {
            when Some {
              when Some {
                id
                nameWithOwner
                description
                stargazerCount
                isPrivate
              }
            }
          }
          pageInfo {
            hasNextPage
            endCursor
          }
        }
      }
    }
  }
`)(githubSelectedData);

export const githubProfile = iso(
  `fn(login: String) => Profile(login, Option.None)`,
);

export const githubProfileRepositories = iso(
  `fn(login: String, after: Option<String>) => Profile(login, after)`,
);

export type GithubProfileSelection = Extract<
  Extract<
    ReturnType<Root__Profile__param['data']['getUnsafe']>,
    { readonly kind: 'Result.Ok' }
  >['value'],
  { readonly kind: 'Async.Ready' }
>['value'];

export function projectProfileRepositories(selected: GithubProfileSelection) {
  const user = selected.user.Some;
  return user == null
    ? null
    : projectGithubRepositoryListPage(user.repositories);
}
