import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Option, Result } from './__isograph/types';
import type { GithubExplanation } from './githubViewData';
import type { createGithubPageLoader } from './loadGithubPage';
export type GithubPage = NonNullable<
  ReturnType<ReturnType<typeof createGithubPageLoader>['getCurrent']>
>;

export type Destination = NonNullable<GithubPage['destination']>;
export type RepositoryPage = Extract<
  Destination,
  { readonly kind: 'GithubDestination.Repository' }
>;
export type ProfilePage = Extract<
  Destination,
  { readonly kind: 'GithubDestination.Profile' }
>;
export type Selected<T> =
  T extends ReadonlyCell<Result<Async<Option<infer Value>>>> ? Value : never;
export type Presentation = {
  readonly requestFailed: ReadonlyCell<boolean>;
  readonly showExplanations: boolean;
  readonly intentExplanation?: GithubExplanation;
};
