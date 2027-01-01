import type { ReadonlyCell } from '@isograph/runtime';
import type { Activity__time__output_type } from '../../../../entities/Activity/fields/time/output_type';
import type { CheckIn__location__output_type } from '../../../../entities/CheckIn/fields/location/output_type';
import type { VetVisit__reason__output_type } from '../../../../entities/VetVisit/fields/reason/output_type';
import type { Activity } from '../../../../types';

export type Activity__ActivityEntry__param = {
  readonly data: ReadonlyCell<{
    readonly CheckIn: {
      readonly location: CheckIn__location__output_type;
    } | null;
    readonly VetVisit: {
      readonly reason: VetVisit__reason__output_type;
    } | null;
    readonly time: Activity__time__output_type;
  }>;
  readonly parameters: {};
  readonly self: Activity;
};
