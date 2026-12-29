import type { ReadonlyCell } from '@isograph/runtime';
import type { President__facts__output_type } from '../../../../entities/President/fields/facts/output_type';
import type { PresidentRef__fetch__read } from '../../../../entities/PresidentRef/fields/fetch/output_type';
import type { Term__Card__output_type } from '../../../../entities/Term/fields/Card/output_type';
import type { TermId } from '../../../../types';

export type Term__TimelineRow__param = {
  readonly data: ReadonlyCell<{
    /** Selecting the portrait opens that president’s gallery. */
    readonly Card: Term__Card__output_type;
    /** Cleveland held office as the 22nd and 24th president. */
    readonly president: {
      /** Only an ID sends a request. A record is there at once. */
      readonly fetch: ReturnType<
        typeof PresidentRef__fetch__read<{
          /** One request returns the birthplace and the fun fact. */
          readonly facts: President__facts__output_type;
        }>
      >;
    };
  }>;
  readonly parameters: {};
  readonly self: TermId;
};
