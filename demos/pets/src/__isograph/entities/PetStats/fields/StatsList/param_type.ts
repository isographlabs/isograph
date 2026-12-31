import type { ReadonlyCell } from '@isograph/runtime';
import type { PetStats__cuteness__output_type } from '../../../../entities/PetStats/fields/cuteness/output_type';
import type { PetStats__intelligence__output_type } from '../../../../entities/PetStats/fields/intelligence/output_type';
import type { PetStats } from '../../../../types';

export type PetStats__StatsList__param = {
  readonly data: ReadonlyCell<{
    readonly cuteness: PetStats__cuteness__output_type;
    readonly intelligence: PetStats__intelligence__output_type;
  }>;
  readonly parameters: {};
  readonly self: PetStats;
};
