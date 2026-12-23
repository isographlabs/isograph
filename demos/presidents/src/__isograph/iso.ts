import type { ItemCleanupPair } from '@isograph/disposable-types';
import type {
  ConstructedField,
  DisposableIdentityWithInput,
  IdentityWithInput,
  MatchesExactString,
  MatchesWhitespaceAndString,
} from '@isograph/runtime';
import type { Assassination__assassin__param } from './Assassination/fields/assassin/param_type';
import type { Connection__edges__param } from './Connection/fields/edges/param_type';
import type { Connection__pageInfo__param } from './Connection/fields/pageInfo/param_type';
import type { Death__date__param } from './Death/fields/date/param_type';
import type { Death__reason__param } from './Death/fields/reason/param_type';
import type { Death__successorName__param } from './Death/fields/successorName/param_type';
import type { Edge__cursor__param } from './Edge/fields/cursor/param_type';
import type { Edge__node__param } from './Edge/fields/node/param_type';
import type { Medical__reason__param } from './Medical/fields/reason/param_type';
import type { Name__asString__param } from './Name/fields/asString/param_type';
import type { PageInfo__endCursor__param } from './PageInfo/fields/endCursor/param_type';
import type { PageInfo__hasNextPage__param } from './PageInfo/fields/hasNextPage/param_type';
import type { President__NameplateControls__param } from './President/fields/NameplateControls/param_type';
import type { President__Portrait__param } from './President/fields/Portrait/param_type';
import type { President__RevealFunFact__param } from './President/fields/RevealFunFact/param_type';
import type { President__TabTitle__param } from './President/fields/TabTitle/param_type';
import type { President__ZoomControls__param } from './President/fields/ZoomControls/param_type';
import type { President__ZoomablePortrait__param } from './President/fields/ZoomablePortrait/param_type';
import type { President__funFact__param } from './President/fields/funFact/param_type';
import type { President__isFavorite__param } from './President/fields/isFavorite/param_type';
import type { President__name__param } from './President/fields/name/param_type';
import type { President__portraitCredit__param } from './President/fields/portraitCredit/param_type';
import type { President__portraitUrl__param } from './President/fields/portraitUrl/param_type';
import type { President__zoom__param } from './President/fields/zoom/param_type';
import type { Resignation__effectiveDate__param } from './Resignation/fields/effectiveDate/param_type';
import type { Resignation__letterUrl__param } from './Resignation/fields/letterUrl/param_type';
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
import type loadable__5176c87b8c8d4281 from './loadables/5176c87b8c8d4281/loadable';
import type loadable__7405ffdfb3036a57 from './loadables/7405ffdfb3036a57/loadable';
import type loadable__8bb7c5c71eafc064 from './loadables/8bb7c5c71eafc064/loadable';
import type loadable__b7a77b7d96dea8f3 from './loadables/b7a77b7d96dea8f3/loadable';
import type loadable__eba049909dfb55be from './loadables/eba049909dfb55be/loadable';
import type {
  Connection,
  Cursor,
  DeathReason,
  Edge,
  Name,
  Option,
  PageInfo,
  President,
  Term,
  TermEnd,
  TermNumber,
} from './types';

type Type0__Term = ItemCleanupPair<ConstructedField<Option<Term>>>;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesWhitespaceAndString<'field Assassination.assassin', $4$T>,
): <
  F extends (input: Assassination__assassin__param) => ConstructedField<Name>,
>(field: F) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Death.date', $4$T>,
): <F extends (input: Death__date__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Death.reason', $4$T>,
): <F extends (input: Death__reason__param) => ConstructedField<DeathReason>>(
  field: F,
) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Death.successorName', $4$T>,
): <F extends (input: Death__successorName__param) => ConstructedField<Name>>(
  field: F,
) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Medical.reason', $4$T>,
): <F extends (input: Medical__reason__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Name.asString', $4$T>,
): <F extends (input: Name__asString__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field PageInfo.endCursor', $4$T>,
): <
  F extends (
    input: PageInfo__endCursor__param,
  ) => ConstructedField<Option<Cursor>>,
>(field: F) => F;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesWhitespaceAndString<'field PageInfo.hasNextPage', $4$T>,
): <
  F extends (input: PageInfo__hasNextPage__param) => ConstructedField<boolean>,
>(field: F) => F;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesWhitespaceAndString<'field President.NameplateControls', $4$T>,
): IdentityWithInput<President__NameplateControls__param>;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field President.Portrait', $4$T>,
): IdentityWithInput<President__Portrait__param>;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesWhitespaceAndString<'field President.RevealFunFact', $4$T>,
): IdentityWithInput<President__RevealFunFact__param>;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field President.TabTitle', $4$T>,
): DisposableIdentityWithInput<President__TabTitle__param>;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesWhitespaceAndString<'field President.ZoomControls', $4$T>,
): IdentityWithInput<President__ZoomControls__param>;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesWhitespaceAndString<'field President.ZoomablePortrait', $4$T>,
): IdentityWithInput<President__ZoomablePortrait__param>;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field President.funFact', $4$T>,
): DisposableIdentityWithInput<President__funFact__param>;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesWhitespaceAndString<'field President.isFavorite', $4$T>,
): IdentityWithInput<President__isFavorite__param>;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field President.name', $4$T>,
): <F extends (input: President__name__param) => ConstructedField<Name>>(
  field: F,
) => F;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesWhitespaceAndString<'field President.portraitCredit', $4$T>,
): <
  F extends (
    input: President__portraitCredit__param,
  ) => ConstructedField<string>,
>(field: F) => F;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesWhitespaceAndString<'field President.portraitUrl', $4$T>,
): <
  F extends (input: President__portraitUrl__param) => ConstructedField<string>,
>(field: F) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field President.zoom', $4$T>,
): IdentityWithInput<President__zoom__param>;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesWhitespaceAndString<'field Resignation.effectiveDate', $4$T>,
): <
  F extends (
    input: Resignation__effectiveDate__param,
  ) => ConstructedField<string>,
>(field: F) => F;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesWhitespaceAndString<'field Resignation.letterUrl', $4$T>,
): <
  F extends (input: Resignation__letterUrl__param) => ConstructedField<string>,
>(field: F) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Root.AllTermsPage', $4$T>,
): IdentityWithInput<Root__AllTermsPage__param>;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Root.FavoritesPage', $4$T>,
): IdentityWithInput<Root__FavoritesPage__param>;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Root.GalleryPage', $4$T>,
): IdentityWithInput<Root__GalleryPage__param>;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Root.LineagePage', $4$T>,
): IdentityWithInput<Root__LineagePage__param>;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesWhitespaceAndString<'field Root.MountRushmorePage', $4$T>,
): IdentityWithInput<Root__MountRushmorePage__param>;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Root.Stepper', $4$T>,
): IdentityWithInput<Root__Stepper__param>;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Root.allTerms', $4$T>,
): <
  F extends (
    input: Root__allTerms__param,
  ) => ItemCleanupPair<ConstructedField<Connection<Term>>>,
>(field: F) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Root.neighbor', $4$T>,
): <F extends (input: Root__neighbor__param) => Type0__Term>(field: F) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Root.terms', $4$T>,
): <
  F extends (
    input: Root__terms__param,
  ) => ItemCleanupPair<ConstructedField<Term>>,
>(field: F) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Root.term', $4$T>,
): <F extends (input: Root__term__param) => Type0__Term>(field: F) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field String.uppercase', $4$T>,
): <F extends (input: String__uppercase__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Term.Card', $4$T>,
): IdentityWithInput<Term__Card__param>;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Term.Lineage', $4$T>,
): IdentityWithInput<Term__Lineage__param>;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Term.Nameplate', $4$T>,
): IdentityWithInput<Term__Nameplate__param>;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Term.number', $4$T>,
): <F extends (input: Term__number__param) => ConstructedField<TermNumber>>(
  field: F,
) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Term.predecessor', $4$T>,
): <F extends (input: Term__predecessor__param) => Type0__Term>(field: F) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Term.president', $4$T>,
): <F extends (input: Term__president__param) => ConstructedField<President>>(
  field: F,
) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Term.termEnd', $4$T>,
): <F extends (input: Term__termEnd__param) => ConstructedField<TermEnd>>(
  field: F,
) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field Term.yearsInOffice', $4$T>,
): <F extends (input: Term__yearsInOffice__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesWhitespaceAndString<'field<T> Connection<T>.edges', $4$T>,
): <
  F extends <T>(
    input: Connection__edges__param<T>,
  ) => ConstructedField<Edge<T>>,
>(field: F) => F;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesWhitespaceAndString<'field<T> Connection<T>.pageInfo', $4$T>,
): <
  F extends <$T>(
    input: Connection__pageInfo__param<$T>,
  ) => ConstructedField<PageInfo>,
>(field: F) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field<T> Edge<T>.cursor', $4$T>,
): <
  F extends <$2$T>(
    input: Edge__cursor__param<$2$T>,
  ) => ConstructedField<Cursor>,
>(field: F) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesWhitespaceAndString<'field<T> Edge<T>.node', $4$T>,
): <F extends <$3$T>(input: Edge__node__param<$3$T>) => ConstructedField<$3$T>>(
  field: F,
) => F;
export function iso<$4$T>(
  literal: $4$T & MatchesExactString<`loadable MountRushmorePage`, $4$T>,
): typeof loadable__b7a77b7d96dea8f3;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesExactString<
      `loadable(ids: Array<PresidentId>) FavoritesPage(ids)`,
      $4$T
    >,
): typeof loadable__7405ffdfb3036a57;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesExactString<
      `loadable(pageSize: PageSize) AllTermsPage(pageSize)`,
      $4$T
    >,
): typeof loadable__5176c87b8c8d4281;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesExactString<
      `loadable(termNumber: TermNumber) GalleryPage(termNumber)`,
      $4$T
    >,
): typeof loadable__eba049909dfb55be;
export function iso<$4$T>(
  literal:
    & $4$T
    & MatchesExactString<
      `loadable(termNumber: TermNumber) LineagePage(termNumber)`,
      $4$T
    >,
): typeof loadable__8bb7c5c71eafc064;
export function iso(_literal: string): never {
  throw new Error(
    'iso: Unexpected invocation at runtime. Either the Babel transform was not set up, or it failed to identify this call site. Make sure it is being used verbatim as `iso`.',
  );
}
