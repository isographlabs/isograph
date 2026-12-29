import type { ReadonlyCell } from '@isograph/runtime';
import type { President__zoom__output_type } from '../../../../entities/President/fields/zoom/output_type';
import type { PresidentId } from '../../../../types';

export type President__ZoomControls__param = {
  readonly data: ReadonlyCell<{
    /** Reopening the portrait restores its original size. */
    readonly zoom: President__zoom__output_type;
  }>;
  readonly parameters: {};
  readonly self: PresidentId;
};
