import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Option, Result } from '../../../../types';
import type { Root__RepositoryPulls__parameters } from './parameters_type';

type Type0__Option = Async<{
  /** Lookup a given repository by the owner and repository name. */
  readonly repository: {
    readonly Some: {
      /** A list of pull requests that have been opened in the repository. */
      readonly items: {
        /** A list of nodes. */
        readonly nodes: {
          readonly Some:
            | ReadonlyArray<{
              readonly Some: {
                /** `true` if the pull request is closed */
                readonly closed: boolean;
                /** The Node ID of the PullRequest object */
                readonly id: string;
                /** Identifies if the pull request is a draft. */
                readonly isDraft: boolean;
                /** Whether or not the pull request was merged. */
                readonly merged: boolean;
                /** Identifies the pull request number. */
                readonly number: number;
                /** Identifies the pull request title. */
                readonly title: string;
              } | null;
            }>
            | null;
        };
        /** Information to aid in pagination. */
        readonly pageInfo: {
          /** When paginating forwards, the cursor to continue. */
          readonly endCursor: Option<string>;
          /** When paginating forwards, are there more items? */
          readonly hasNextPage: boolean;
        };
      };
    } | null;
  };
}>;
export type Root__RepositoryPulls__param = {
  readonly data: ReadonlyCell<Result<Type0__Option>>;
  readonly parameters: Root__RepositoryPulls__parameters;
  readonly self: null;
};
