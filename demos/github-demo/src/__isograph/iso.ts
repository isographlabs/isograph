import type {
  IdentityWithInput,
  MatchesExactString,
  MatchesWhitespaceAndString,
} from '@isograph/runtime';
import type { Repository__RepositoryDescription__param } from './entities/Repository/fields/RepositoryDescription/param_type';
import type { Root__IssueComments__param } from './entities/Root/fields/IssueComments/param_type';
import type { Root__IssueDetail__param } from './entities/Root/fields/IssueDetail/param_type';
import type { Root__Profile__param } from './entities/Root/fields/Profile/param_type';
import type { Root__PullRequestComments__param } from './entities/Root/fields/PullRequestComments/param_type';
import type { Root__PullRequestDetail__param } from './entities/Root/fields/PullRequestDetail/param_type';
import type { Root__RepositoryOverview__param } from './entities/Root/fields/RepositoryOverview/param_type';
import type { Root__RepositoryPeople__param } from './entities/Root/fields/RepositoryPeople/param_type';
import type { Root__RepositoryPulls__param } from './entities/Root/fields/RepositoryPulls/param_type';
import type { Root__SignedInViewer__param } from './entities/Root/fields/SignedInViewer/param_type';
import type { Root__ViewerRepositories__param } from './entities/Root/fields/ViewerRepositories/param_type';
import type { User__ProfileBio__param } from './entities/User/fields/ProfileBio/param_type';
import type { User__ProfileName__param } from './entities/User/fields/ProfileName/param_type';
import type loadable__169591aef245ef28 from './loadables/169591aef245ef28/loadable';
import type loadable__173ae1af87f35ba1 from './loadables/173ae1af87f35ba1/loadable';
import type loadable__1b170568fb3ecde5 from './loadables/1b170568fb3ecde5/loadable';
import type loadable__45861697d7aa9a11 from './loadables/45861697d7aa9a11/loadable';
import type loadable__97f581010c3d18a2 from './loadables/97f581010c3d18a2/loadable';
import type loadable__9bd0952c4811bf3a from './loadables/9bd0952c4811bf3a/loadable';
import type loadable__9d723aad2436a491 from './loadables/9d723aad2436a491/loadable';
import type loadable__c35652d956d9aef2 from './loadables/c35652d956d9aef2/loadable';
import type loadable__c7f1c9c64a211a48 from './loadables/c7f1c9c64a211a48/loadable';
import type loadable__d6c20b6eb8f37584 from './loadables/d6c20b6eb8f37584/loadable';
import type loadable__e94f6b7ea5bd0f1c from './loadables/e94f6b7ea5bd0f1c/loadable';

export function iso<T>(
  literal:
    & T
    & MatchesWhitespaceAndString<'field Repository.RepositoryDescription', T>,
): IdentityWithInput<Repository__RepositoryDescription__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.IssueComments', T>,
): IdentityWithInput<Root__IssueComments__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.IssueDetail', T>,
): IdentityWithInput<Root__IssueDetail__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.Profile', T>,
): IdentityWithInput<Root__Profile__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.PullRequestComments', T>,
): IdentityWithInput<Root__PullRequestComments__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.PullRequestDetail', T>,
): IdentityWithInput<Root__PullRequestDetail__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.RepositoryOverview', T>,
): IdentityWithInput<Root__RepositoryOverview__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.RepositoryPeople', T>,
): IdentityWithInput<Root__RepositoryPeople__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.RepositoryPulls', T>,
): IdentityWithInput<Root__RepositoryPulls__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.SignedInViewer', T>,
): IdentityWithInput<Root__SignedInViewer__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.ViewerRepositories', T>,
): IdentityWithInput<Root__ViewerRepositories__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field User.ProfileBio', T>,
): IdentityWithInput<User__ProfileBio__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field User.ProfileName', T>,
): IdentityWithInput<User__ProfileName__param>;
export function iso<T>(
  literal:
    & T
    & MatchesExactString<
      `
    fn(
      owner: String
      name: String
      first: Number
      after: Option<String>
    ) => RepositoryPeople(owner, name, first, after)
  `,
      T
    >,
): typeof loadable__9bd0952c4811bf3a;
export function iso<T>(
  literal:
    & T
    & MatchesExactString<
      `
    fn(
      owner: String
      name: String
      first: Number
      after: Option<String>
    ) => RepositoryPulls(owner, name, first, after)
  `,
      T
    >,
): typeof loadable__9d723aad2436a491;
export function iso<T>(
  literal:
    & T
    & MatchesExactString<
      `
    fn(
      owner: String
      name: String
      number: Number
      first: Number
      after: Option<String>
    ) => IssueComments(owner, name, number, first, after)
  `,
      T
    >,
): typeof loadable__d6c20b6eb8f37584;
export function iso<T>(
  literal:
    & T
    & MatchesExactString<
      `
    fn(
      owner: String
      name: String
      number: Number
      first: Number
      after: Option<String>
    ) => PullRequestComments(owner, name, number, first, after)
  `,
      T
    >,
): typeof loadable__97f581010c3d18a2;
export function iso<T>(
  literal:
    & T
    & MatchesExactString<
      `
    fn(owner: String, name: String, number: Number) => IssueDetail(
      owner
      name
      number
    )
  `,
      T
    >,
): typeof loadable__169591aef245ef28;
export function iso<T>(
  literal:
    & T
    & MatchesExactString<
      `
    fn(owner: String, name: String, number: Number) => PullRequestDetail(
      owner
      name
      number
    )
  `,
      T
    >,
): typeof loadable__173ae1af87f35ba1;
export function iso<T>(
  literal:
    & T
    & MatchesExactString<
      `
  fn(first: Number, after: Option<String>) => ViewerRepositories(first, after)
`,
      T
    >,
): typeof loadable__e94f6b7ea5bd0f1c;
export function iso<T>(
  literal: T & MatchesExactString<`fn() => SignedInViewer`, T>,
): typeof loadable__c35652d956d9aef2;
export function iso<T>(
  literal:
    & T
    & MatchesExactString<`fn(login: String) => Profile(login, Option.None)`, T>,
): typeof loadable__45861697d7aa9a11;
export function iso<T>(
  literal:
    & T
    & MatchesExactString<
      `fn(login: String, after: Option<String>) => Profile(login, after)`,
      T
    >,
): typeof loadable__1b170568fb3ecde5;
export function iso<T>(
  literal:
    & T
    & MatchesExactString<
      `fn(owner: String, name: String) => RepositoryOverview(owner, name)`,
      T
    >,
): typeof loadable__c7f1c9c64a211a48;
export function iso(_literal: string): never {
  throw new Error(
    'iso: Unexpected invocation at runtime. Either the Babel transform was not set up, or it failed to identify this call site. Make sure it is being used verbatim as `iso`.',
  );
}
