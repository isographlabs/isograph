import type { ItemCleanupPair } from '@isograph/disposable-types';
import type {
  ConstructedField,
  DisposableIdentityWithInput,
  Entity,
  IdentityWithInput,
  MatchesWhitespaceAndString,
} from '@isograph/runtime';
import type { Assassination__assassin__param } from './Assassination/fields/assassin/param_type';
import type { Death__date__param } from './Death/fields/date/param_type';
import type { Death__reason__param } from './Death/fields/reason/param_type';
import type { Death__successorName__param } from './Death/fields/successorName/param_type';
import type { Medical__reason__param } from './Medical/fields/reason/param_type';
import type { Name__asString__param } from './Name/fields/asString/param_type';
import type { President__NameplateControls__param } from './President/fields/NameplateControls/param_type';
import type { President__Portrait__param } from './President/fields/Portrait/param_type';
import type { President__TabTitle__param } from './President/fields/TabTitle/param_type';
import type { President__ZoomControls__param } from './President/fields/ZoomControls/param_type';
import type { President__ZoomablePortrait__param } from './President/fields/ZoomablePortrait/param_type';
import type { President__isFavorite__param } from './President/fields/isFavorite/param_type';
import type { President__name__param } from './President/fields/name/param_type';
import type { President__portraitCredit__param } from './President/fields/portraitCredit/param_type';
import type { President__portraitUrl__param } from './President/fields/portraitUrl/param_type';
import type { President__zoom__param } from './President/fields/zoom/param_type';
import type { Resignation__effectiveDate__param } from './Resignation/fields/effectiveDate/param_type';
import type { Resignation__letterUrl__param } from './Resignation/fields/letterUrl/param_type';
import type entrypoint_Root__AllTermsPage from './Root/entrypoints/AllTermsPage/entrypoint';
import type entrypoint_Root__FavoritesPage from './Root/entrypoints/FavoritesPage/entrypoint';
import type entrypoint_Root__GalleryPage from './Root/entrypoints/GalleryPage/entrypoint';
import type entrypoint_Root__LineagePage from './Root/entrypoints/LineagePage/entrypoint';
import type entrypoint_Root__MountRushmorePage from './Root/entrypoints/MountRushmorePage/entrypoint';
import type { Root__AllTermsPage__param } from './Root/fields/AllTermsPage/param_type';
import type { Root__FavoritesPage__param } from './Root/fields/FavoritesPage/param_type';
import type { Root__GalleryPage__param } from './Root/fields/GalleryPage/param_type';
import type { Root__LineagePage__param } from './Root/fields/LineagePage/param_type';
import type { Root__MountRushmorePage__param } from './Root/fields/MountRushmorePage/param_type';
import type { Root__Stepper__param } from './Root/fields/Stepper/param_type';
import type { Root__allTerms__param } from './Root/fields/allTerms/param_type';
import type { Root__neighbor__param } from './Root/fields/neighbor/param_type';
import type { Root__term__param } from './Root/fields/term/param_type';
import type { Root__terms__param } from './Root/fields/terms/param_type';
import type { String__uppercase__param } from './String/fields/uppercase/param_type';
import type { Term__Card__param } from './Term/fields/Card/param_type';
import type { Term__Lineage__param } from './Term/fields/Lineage/param_type';
import type { Term__Nameplate__param } from './Term/fields/Nameplate/param_type';
import type { Term__number__param } from './Term/fields/number/param_type';
import type { Term__predecessor__param } from './Term/fields/predecessor/param_type';
import type { Term__president__param } from './Term/fields/president/param_type';
import type { Term__termEnd__param } from './Term/fields/termEnd/param_type';
import type { Term__yearsInOffice__param } from './Term/fields/yearsInOffice/param_type';
import type {
  DeathReason,
  Name,
  Option,
  President,
  Term,
  TermEnd,
  TermNumber,
} from './types';

type Type0__Term = ItemCleanupPair<ConstructedField<Option<Term>>>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entity Root', T>,
): Entity;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Root.AllTermsPage', T>,
): typeof entrypoint_Root__AllTermsPage;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Root.FavoritesPage', T>,
): typeof entrypoint_Root__FavoritesPage;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Root.GalleryPage', T>,
): typeof entrypoint_Root__GalleryPage;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Root.LineagePage', T>,
): typeof entrypoint_Root__LineagePage;
export function iso<T>(
  literal:
    & T
    & MatchesWhitespaceAndString<'entrypoint Root.MountRushmorePage', T>,
): typeof entrypoint_Root__MountRushmorePage;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Assassination.assassin', T>,
): <
  F extends (input: Assassination__assassin__param) => ConstructedField<Name>,
>(field: F) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Death.date', T>,
): <F extends (input: Death__date__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Death.reason', T>,
): <F extends (input: Death__reason__param) => ConstructedField<DeathReason>>(
  field: F,
) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Death.successorName', T>,
): <F extends (input: Death__successorName__param) => ConstructedField<Name>>(
  field: F,
) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Medical.reason', T>,
): <F extends (input: Medical__reason__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Name.asString', T>,
): <F extends (input: Name__asString__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<T>(
  literal:
    & T
    & MatchesWhitespaceAndString<'field President.NameplateControls', T>,
): IdentityWithInput<President__NameplateControls__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.Portrait', T>,
): IdentityWithInput<President__Portrait__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.TabTitle', T>,
): DisposableIdentityWithInput<President__TabTitle__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.ZoomControls', T>,
): IdentityWithInput<President__ZoomControls__param>;
export function iso<T>(
  literal:
    & T
    & MatchesWhitespaceAndString<'field President.ZoomablePortrait', T>,
): IdentityWithInput<President__ZoomablePortrait__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.isFavorite', T>,
): IdentityWithInput<President__isFavorite__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.name', T>,
): <F extends (input: President__name__param) => ConstructedField<Name>>(
  field: F,
) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.portraitCredit', T>,
): <
  F extends (
    input: President__portraitCredit__param,
  ) => ConstructedField<string>,
>(field: F) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.portraitUrl', T>,
): <
  F extends (input: President__portraitUrl__param) => ConstructedField<string>,
>(field: F) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.zoom', T>,
): IdentityWithInput<President__zoom__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Resignation.effectiveDate', T>,
): <
  F extends (
    input: Resignation__effectiveDate__param,
  ) => ConstructedField<string>,
>(field: F) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Resignation.letterUrl', T>,
): <
  F extends (input: Resignation__letterUrl__param) => ConstructedField<string>,
>(field: F) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.AllTermsPage', T>,
): IdentityWithInput<Root__AllTermsPage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.FavoritesPage', T>,
): IdentityWithInput<Root__FavoritesPage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.GalleryPage', T>,
): IdentityWithInput<Root__GalleryPage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.LineagePage', T>,
): IdentityWithInput<Root__LineagePage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.MountRushmorePage', T>,
): IdentityWithInput<Root__MountRushmorePage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.Stepper', T>,
): IdentityWithInput<Root__Stepper__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.allTerms', T>,
): <F extends (input: Root__allTerms__param) => ConstructedField<Term>>(
  field: F,
) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.neighbor', T>,
): <F extends (input: Root__neighbor__param) => Type0__Term>(field: F) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.terms', T>,
): <
  F extends (
    input: Root__terms__param,
  ) => ItemCleanupPair<ConstructedField<Term>>,
>(field: F) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.term', T>,
): <F extends (input: Root__term__param) => Type0__Term>(field: F) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field String.uppercase', T>,
): <F extends (input: String__uppercase__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Term.Card', T>,
): IdentityWithInput<Term__Card__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Term.Lineage', T>,
): IdentityWithInput<Term__Lineage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Term.Nameplate', T>,
): IdentityWithInput<Term__Nameplate__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Term.number', T>,
): <F extends (input: Term__number__param) => ConstructedField<TermNumber>>(
  field: F,
) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Term.predecessor', T>,
): <F extends (input: Term__predecessor__param) => Type0__Term>(field: F) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Term.president', T>,
): <F extends (input: Term__president__param) => ConstructedField<President>>(
  field: F,
) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Term.termEnd', T>,
): <F extends (input: Term__termEnd__param) => ConstructedField<TermEnd>>(
  field: F,
) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Term.yearsInOffice', T>,
): <F extends (input: Term__yearsInOffice__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso(_literal: string): never {
  throw new Error(
    'iso: Unexpected invocation at runtime. Either the Babel transform was not set up, or it failed to identify this call site. Make sure it is being used verbatim as `iso`.',
  );
}
