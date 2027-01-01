import type { ReadonlyCell } from '@isograph/runtime';
import type { Pet__age__read } from '../../../../entities/Pet/fields/age/output_type';
import type { Pet__name__read } from '../../../../entities/Pet/fields/name/output_type';
import type { Pet__tagline__read } from '../../../../entities/Pet/fields/tagline/output_type';
import type { Async, Result } from '../../../../types';

type Type0__Result = Async<Result<string>>;
export type Pet__PetCard__param = {
  readonly data: ReadonlyCell<{
    /** It's just a number. */
    readonly age: ReturnType<typeof Pet__age__read<Async<Result<number>>>>;
    readonly id: string;
    /** What do you call the pet when you're happy? */
    readonly name: ReturnType<typeof Pet__name__read<Type0__Result>>;
    /** If your pet was a superhero */
    readonly tagline: ReturnType<typeof Pet__tagline__read<Type0__Result>>;
  }>;
  readonly parameters: {};
  readonly self: string;
};
