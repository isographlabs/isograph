import type { ReadonlyCell } from '@isograph/runtime';
import type { User__ProfileBio__output_type } from '../../../../entities/User/fields/ProfileBio/output_type';
import type { User__ProfileName__output_type } from '../../../../entities/User/fields/ProfileName/output_type';
import type { Async, Option, Result } from '../../../../types';
import type { Root__Profile__parameters } from './parameters_type';

type Type0__User = {
  /** Lookup a user by login. */
  readonly user: {
    readonly Some: {
      /** The Node ID of the User object */
      readonly id: string;
      /** The username used to login. */
      readonly login: string;
      readonly profileBio: User__ProfileBio__output_type;
      readonly profileName: User__ProfileName__output_type;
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
    } | null;
  };
};
export type Root__Profile__param = {
  readonly data: ReadonlyCell<Result<Async<Type0__User>>>;
  readonly parameters: Root__Profile__parameters;
  readonly self: null;
};
