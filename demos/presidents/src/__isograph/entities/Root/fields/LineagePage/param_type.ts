import type { ReadonlyCell } from '@isograph/runtime';
import type { President__tabTitle__output_type } from '../../../../entities/President/fields/tabTitle/output_type';
import type { Term__Lineage__output_type } from '../../../../entities/Term/fields/Lineage/output_type';
import type { Async, Option, Result } from '../../../../types';
import type { Root__LineagePage__parameters } from './parameters_type';

export type Root__LineagePage__param = {
  readonly data: ReadonlyCell<
    Async<
      Result<
        Option<{
          /** The demo ends with Nixon (37). Looking up 38 returns None. */
          readonly term: {
            /** Each card loads its predecessor, one at a time, back to Washington. */
            readonly Lineage: Term__Lineage__output_type;
            readonly title: Async<
              Result<{
                /** Cleveland held office as the 22nd and 24th president. */
                readonly president: {
                  /** Only an ID sends a request. A record is there at once. */
                  readonly fetch: {
                    /** Leaving the page restores the original browser tab title. */
                    readonly tabTitle: President__tabTitle__output_type;
                  };
                };
              }>
            >;
          };
        }>
      >
    >
  >;
  readonly parameters: Root__LineagePage__parameters;
  readonly self: null;
};
