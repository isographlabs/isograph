import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Option, Result } from '../../../../types';
import type { Root__RepositoryPeople__parameters } from './parameters_type';

type Type0__Option = Async<{
  /** Lookup a given repository by the owner and repository name. */
  readonly repository: {
    readonly Some: {
      /** A list of users that can be assigned to issues in this repository. */
      readonly items: {
        /** A list of nodes. */
        readonly nodes: {
          readonly Some:
            | ReadonlyArray<{
              readonly Some: {
                /** The Node ID of the User object */
                readonly id: string;
                /** The username used to login. */
                readonly login: string;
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
export type Root__RepositoryPeople__param = {
  readonly data: ReadonlyCell<Result<Type0__Option>>;
  readonly parameters: Root__RepositoryPeople__parameters;
  readonly self: null;
};
