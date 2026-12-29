import type { ReadonlyCell } from '@isograph/runtime';
import type { Name, PresidentId } from '../../../../types';

export type President__tabTitle__param = {
  readonly data: ReadonlyCell<{
    /** The gallery and browser tab use the same name. */
    readonly name: Name;
  }>;
  readonly parameters: {};
  readonly self: PresidentId;
};
