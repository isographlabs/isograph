import type { ReadonlyCell } from '@isograph/runtime';
import type { President__Portrait__output_type } from '../../../../entities/President/fields/Portrait/output_type';
import type { President__ZoomControls__output_type } from '../../../../entities/President/fields/ZoomControls/output_type';
import type { President__zoom__output_type } from '../../../../entities/President/fields/zoom/output_type';
import type { PresidentId } from '../../../../types';

export type President__ZoomablePortrait__param = {
  readonly data: ReadonlyCell<{
    readonly Portrait: President__Portrait__output_type;
    readonly ZoomControls: President__ZoomControls__output_type;
    readonly zoom: President__zoom__output_type;
  }>;
  readonly parameters: readonly [];
  readonly self: PresidentId;
};
