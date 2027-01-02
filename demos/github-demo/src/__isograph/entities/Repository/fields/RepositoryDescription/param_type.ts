import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Option, Result } from '../../../../types';

export type Repository__RepositoryDescription__param = {
  readonly data: ReadonlyCell<
    Result<
      Async<{
        /** The description of the repository. */
        readonly description: Option<string>;
      }>
    >
  >;
  readonly parameters: {};
  readonly self: string;
};
