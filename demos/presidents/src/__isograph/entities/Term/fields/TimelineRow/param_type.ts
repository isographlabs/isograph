import type { ReadonlyCell } from '@isograph/runtime';
import type { President__facts__output_type } from '../../../../entities/President/fields/facts/output_type';
import type { Term__Card__output_type } from '../../../../entities/Term/fields/Card/output_type';
import type { TermNumber } from '../../../../types';

export type Term__TimelineRow__param = {
  readonly data: ReadonlyCell<{
    readonly Card: Term__Card__output_type;
    readonly president: {
      readonly facts: President__facts__output_type;
    };
  }>;
  readonly parameters: readonly [];
  readonly self: TermNumber;
};
