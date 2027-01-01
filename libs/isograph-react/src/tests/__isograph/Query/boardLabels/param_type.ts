import { type Square____link__output_type } from '../../Square/__link/output_type';
import type { StartUpdate } from '@isograph/react';

export type Query__boardLabels__param = {
  readonly data: {
    readonly board: ReadonlyArray<(ReadonlyArray<({
      /**
A store Link for the Square type.
      */
      readonly __link: Square____link__output_type,
      readonly label: string,
    } | null)> | null)>,
  },
  readonly parameters: Record<PropertyKey, never>,
  readonly startUpdate: StartUpdate<{
    get board(): ReadonlyArray<(ReadonlyArray<({
      /**
A store Link for the Square type.
      */
      readonly __link: Square____link__output_type,
      readonly label: string,
    } | null)> | null)>,
    set board(value: ReadonlyArray<(ReadonlyArray<({ __link: Square____link__output_type } | null)> | null)>),
  }>,
};
