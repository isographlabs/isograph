import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Option, Result } from '../../../../types';

export type User__ProfileBio__param = {
  readonly data: ReadonlyCell<
    Result<
      Async<{
        /** The user's public profile bio. */
        readonly bio: Option<string>;
      }>
    >
  >;
  readonly parameters: {};
  readonly self: string;
};
