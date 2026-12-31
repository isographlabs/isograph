import type { ReadonlyCell } from '@isograph/runtime';
import type { Pet__age__output_type } from '../../../../entities/Pet/fields/age/output_type';
import type { Pet__name__output_type } from '../../../../entities/Pet/fields/name/output_type';
import type { Pet__tagline__output_type } from '../../../../entities/Pet/fields/tagline/output_type';

export type Pet__PetCard__param = {
  readonly data: ReadonlyCell<{
    readonly age: Pet__age__output_type;
    readonly id: string;
    readonly name: Pet__name__output_type;
    readonly tagline: Pet__tagline__output_type;
  }>;
  readonly parameters: {};
  readonly self: string;
};
