import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Option, Result } from '../../../../types';

export type User__ProfileName__param = {
  readonly data: ReadonlyCell<
    Result<
      Async<{
        /** The user's public profile name. */
        readonly name: Option<string>;
      }>
    >
  >;
  readonly parameters: {};
  readonly self: string;
};
