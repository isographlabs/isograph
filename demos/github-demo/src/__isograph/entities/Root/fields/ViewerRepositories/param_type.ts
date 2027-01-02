import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Option, Result } from '../../../../types';
import type { Root__ViewerRepositories__parameters } from './parameters_type';

type Type0__Option = Result<
  Async<{
    /** The currently authenticated user. */
    readonly viewer: {
      /** A list of repositories that the user owns. */
      readonly repositories: {
        /** A list of nodes. */
        readonly nodes: {
          readonly Some:
            | ReadonlyArray<{
              readonly Some: {
                /** The description of the repository. */
                readonly description: Option<string>;
                /** The Node ID of the Repository object */
                readonly id: string;
                /** Identifies if the repository is private or internal. */
                readonly isPrivate: boolean;
                /** The repository's name with owner. */
                readonly nameWithOwner: string;
                /** Returns a count of how many stargazers there are on this object */
                readonly stargazerCount: number;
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
    };
  }>
>;
export type Root__ViewerRepositories__param = {
  readonly data: ReadonlyCell<Type0__Option>;
  readonly parameters: Root__ViewerRepositories__parameters;
  readonly self: null;
};
