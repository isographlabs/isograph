import type { ReadonlyCell } from '@isograph/runtime';
import type { President__Portrait__output_type } from '../../../../entities/President/fields/Portrait/output_type';
import type { President__ZoomControls__output_type } from '../../../../entities/President/fields/ZoomControls/output_type';
import type { President__zoom__output_type } from '../../../../entities/President/fields/zoom/output_type';
import type { PresidentId } from '../../../../types';

export type President__ZoomablePortrait__param = {
  readonly data: ReadonlyCell<{
    /** The image stays hidden until it has finished loading. */
    readonly Portrait: President__Portrait__output_type;
    /** Zoom in half steps from 1× to 3× or return to the original size. */
    readonly ZoomControls: President__ZoomControls__output_type;
    /** Reopening the portrait restores its original size. */
    readonly zoom: President__zoom__output_type;
  }>;
  readonly parameters: {};
  readonly self: PresidentId;
};
