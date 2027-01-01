import type {
  ConstructedField,
  Entity,
  IdentityWithInput,
  MatchesExactString,
  MatchesWhitespaceAndString,
} from '@isograph/runtime';
import type { Activity__ActivityEntry__param } from './entities/Activity/fields/ActivityEntry/param_type';
import type { NewsfeedEdge__NewsfeedEntry__param } from './entities/NewsfeedEdge/fields/NewsfeedEntry/param_type';
import type { NewsfeedItem__NewsfeedDetails__param } from './entities/NewsfeedItem/fields/NewsfeedDetails/param_type';
import type { Pet__PetCard__param } from './entities/Pet/fields/PetCard/param_type';
import type { Pet__PetDetails__param } from './entities/Pet/fields/PetDetails/param_type';
import type { PetEdge__PetOfEdge__param } from './entities/PetEdge/fields/PetOfEdge/param_type';
import type { PetStats__StatsList__param } from './entities/PetStats/fields/StatsList/param_type';
import type { Root__HomePage__param } from './entities/Root/fields/HomePage/param_type';
import type { Root__PetPage__param } from './entities/Root/fields/PetPage/param_type';
import type { Root__favoritePet__param } from './entities/Root/fields/favoritePet/param_type';
import type loadable__52434a9079778c9a from './loadables/52434a9079778c9a/loadable';
import type loadable__99fae15394b0d500 from './loadables/99fae15394b0d500/loadable';
import type { Pet } from './types';

export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entity DateTime', T>,
): Entity;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Activity.ActivityEntry', T>,
): IdentityWithInput<Activity__ActivityEntry__param>;
export function iso<T>(
  literal:
    & T
    & MatchesWhitespaceAndString<'field NewsfeedEdge.NewsfeedEntry', T>,
): IdentityWithInput<NewsfeedEdge__NewsfeedEntry__param>;
export function iso<T>(
  literal:
    & T
    & MatchesWhitespaceAndString<'field NewsfeedItem.NewsfeedDetails', T>,
): IdentityWithInput<NewsfeedItem__NewsfeedDetails__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Pet.PetCard', T>,
): IdentityWithInput<Pet__PetCard__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Pet.PetDetails', T>,
): IdentityWithInput<Pet__PetDetails__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field PetEdge.PetOfEdge', T>,
): IdentityWithInput<PetEdge__PetOfEdge__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field PetStats.StatsList', T>,
): IdentityWithInput<PetStats__StatsList__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.HomePage', T>,
): IdentityWithInput<Root__HomePage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.PetPage', T>,
): IdentityWithInput<Root__PetPage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.favoritePet', T>,
): <F extends (input: Root__favoritePet__param) => ConstructedField<Pet>>(
  field: F,
) => F;
export function iso<T>(
  literal: T & MatchesExactString<`fn() => HomePage`, T>,
): typeof loadable__52434a9079778c9a;
export function iso<T>(
  literal: T & MatchesExactString<`fn(id: String) => PetPage(id)`, T>,
): typeof loadable__99fae15394b0d500;
export function iso(_literal: string): never {
  throw new Error(
    'iso: Unexpected invocation at runtime. Either the Babel transform was not set up, or it failed to identify this call site. Make sure it is being used verbatim as `iso`.',
  );
}
