import type { ReadonlyCell } from '@isograph/runtime';
import type { Pet__age__output_type } from '../../../../entities/Pet/fields/age/output_type';
import type { Pet__name__output_type } from '../../../../entities/Pet/fields/name/output_type';
import type { Pet__species__output_type } from '../../../../entities/Pet/fields/species/output_type';
import type { Pet__tagline__output_type } from '../../../../entities/Pet/fields/tagline/output_type';

export type Pet__PetCard__param = {
  readonly data: ReadonlyCell<{
    /** It's just a number. */
    readonly age: Pet__age__output_type;
    readonly id: string;
    /** What do you call the pet when you're happy? */
    readonly name: Pet__name__output_type;
    readonly species: Pet__species__output_type;
    /** If your pet was a superhero */
    readonly tagline: Pet__tagline__output_type;
  }>;
  readonly parameters: {};
  readonly self: string;
};
