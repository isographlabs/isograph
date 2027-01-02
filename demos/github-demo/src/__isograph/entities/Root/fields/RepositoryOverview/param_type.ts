import type { ReadonlyCell } from '@isograph/runtime';
import type { Repository__RepositoryDescription__output_type } from '../../../../entities/Repository/fields/RepositoryDescription/output_type';
import type { Async, Option, Result } from '../../../../types';
import type { Root__RepositoryOverview__parameters } from './parameters_type';

export type Root__RepositoryOverview__param = {
  readonly data: ReadonlyCell<
    Result<
      Async<
        Option<{
          /** Lookup a given repository by the owner and repository name. */
          readonly repository: {
            /** The Node ID of the Repository object */
            readonly id: string;
            /** Identifies if the repository is private or internal. */
            readonly isPrivate: boolean;
            /** The repository's name with owner. */
            readonly nameWithOwner: string;
            readonly repositoryDescription:
              Repository__RepositoryDescription__output_type;
            /** Returns a count of how many stargazers there are on this object */
            readonly stargazerCount: number;
          };
        }>
      >
    >
  >;
  readonly parameters: Root__RepositoryOverview__parameters;
  readonly self: null;
};
