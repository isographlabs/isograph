import type {
  ConstructedField,
  IdentityWithInput,
  MatchesExactString,
  MatchesWhitespaceAndString,
} from '@isograph/runtime';
import type { Root__SillyPage__param } from './entities/Root/fields/SillyPage/param_type';
import type { SillyPet__Wish__param } from './entities/SillyPet/fields/Wish/param_type';
import type { SillyPet__greeting__param } from './entities/SillyPet/fields/greeting/param_type';
import type { SillyPet__mood__param } from './entities/SillyPet/fields/mood/param_type';
import type { String__uppercase__param } from './entities/String/fields/uppercase/param_type';
import type loadable__3a6e611cc405f2cb from './loadables/3a6e611cc405f2cb/loadable';
import type { SillyFood, SillyMood } from './types';

export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.SillyPage', T>,
): IdentityWithInput<Root__SillyPage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field SillyPet.Wish', T>,
): IdentityWithInput<SillyPet__Wish__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field SillyPet.greeting', T>,
): IdentityWithInput<SillyPet__greeting__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field SillyPet.mood', T>,
): <
  F extends (
    input: SillyPet__mood__param,
  ) => ConstructedField<SillyMood<SillyFood>>,
>(field: F) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field String.uppercase', T>,
): <F extends (input: String__uppercase__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<T>(
  literal: T & MatchesExactString<`fn() => SillyPage`, T>,
): typeof loadable__3a6e611cc405f2cb;
export function iso(_literal: string): never {
  throw new Error(
    'iso: Unexpected invocation at runtime. Either the Babel transform was not set up, or it failed to identify this call site. Make sure it is being used verbatim as `iso`.',
  );
}
