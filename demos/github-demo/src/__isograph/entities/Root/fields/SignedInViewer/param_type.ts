import type { ReadonlyCell } from '@isograph/runtime';
import type { User__ProfileName__output_type } from '../../../../entities/User/fields/ProfileName/output_type';
import type { Async, Result } from '../../../../types';

export type Root__SignedInViewer__param = {
  readonly data: ReadonlyCell<
    Result<
      Async<{
        /** The currently authenticated user. */
        readonly viewer: {
          /** The Node ID of the User object */
          readonly id: string;
          /** The username used to login. */
          readonly login: string;
          readonly profileName: User__ProfileName__output_type;
        };
      }>
    >
  >;
  readonly parameters: {};
  readonly self: null;
};
