import type { ItemCleanupPair } from '@isograph/disposable-types';
import type {
  ConstructedField,
  DisposableIdentityWithInput,
  IdentityWithInput,
  MatchesExactString,
  MatchesWhitespaceAndString,
} from '@isograph/runtime';
import type loadable__32a30f608cb659a9 from './$loadables/32a30f608cb659a9/loadable';
import type loadable__3e3a43e463de91fe from './$loadables/3e3a43e463de91fe/loadable';
import type loadable__69e1e2a1a39aa6e7 from './$loadables/69e1e2a1a39aa6e7/loadable';
import type loadable__8b0f5dd4ebeb4483 from './$loadables/8b0f5dd4ebeb4483/loadable';
import type loadable__8d5045f10563d686 from './$loadables/8d5045f10563d686/loadable';
import type { Assassination__assassin__param } from './Assassination/fields/assassin/param_type';
import type { Connection__edges__param } from './Connection/fields/edges/param_type';
import type { Connection__pageInfo__param } from './Connection/fields/pageInfo/param_type';
import type { Death__date__param } from './Death/fields/date/param_type';
import type { Death__reason__param } from './Death/fields/reason/param_type';
import type { Death__successorName__param } from './Death/fields/successorName/param_type';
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
import type { President__birthplace__param } from './President/fields/birthplace/param_type';
import type { President__facts__param } from './President/fields/facts/param_type';
import type { President__funFact__param } from './President/fields/funFact/param_type';
import type { President__isFavorite__param } from './President/fields/isFavorite/param_type';
import type { President__name__param } from './President/fields/name/param_type';
import type { President__portraitCredit__param } from './President/fields/portraitCredit/param_type';
import type { President__portraitUrl__param } from './President/fields/portraitUrl/param_type';
import type { President__zoom__param } from './President/fields/zoom/param_type';
import type { Resignation__effectiveDate__param } from './Resignation/fields/effectiveDate/param_type';
import type { Resignation__letterUrl__param } from './Resignation/fields/letterUrl/param_type';
import type { Root__GalleryPage__param } from './Root/fields/GalleryPage/param_type';
import type { Root__LineagePage__param } from './Root/fields/LineagePage/param_type';
import type { Root__MountRushmorePage__param } from './Root/fields/MountRushmorePage/param_type';
import type { Root__Stepper__param } from './Root/fields/Stepper/param_type';
import type { Root__TimelinePage__param } from './Root/fields/TimelinePage/param_type';
import type { Root__neighbor__param } from './Root/fields/neighbor/param_type';
import type { Root__presidentsConnection__param } from './Root/fields/presidentsConnection/param_type';
import type { Root__term__param } from './Root/fields/term/param_type';
import type { Root__terms__param } from './Root/fields/terms/param_type';
import type { String__uppercase__param } from './String/fields/uppercase/param_type';
import type { Term__Card__param } from './Term/fields/Card/param_type';
import type { Term__Lineage__param } from './Term/fields/Lineage/param_type';
import type { Term__Nameplate__param } from './Term/fields/Nameplate/param_type';
import type { Term__TimelineRow__param } from './Term/fields/TimelineRow/param_type';
import type { Term__number__param } from './Term/fields/number/param_type';
import type { Term__predecessor__param } from './Term/fields/predecessor/param_type';
import type { Term__president__param } from './Term/fields/president/param_type';
import type { Term__termEnd__param } from './Term/fields/termEnd/param_type';
import type { Term__yearsInOffice__param } from './Term/fields/yearsInOffice/param_type';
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
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesWhitespaceAndString<'field Assassination.assassin', $3$T>,
): <
  F extends (input: Assassination__assassin__param) => ConstructedField<Name>,
>(field: F) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Death.date', $3$T>,
): <F extends (input: Death__date__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Death.reason', $3$T>,
): <F extends (input: Death__reason__param) => ConstructedField<DeathReason>>(
  field: F,
) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Death.successorName', $3$T>,
): <F extends (input: Death__successorName__param) => ConstructedField<Name>>(
  field: F,
) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Medical.reason', $3$T>,
): <F extends (input: Medical__reason__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Name.asString', $3$T>,
): <F extends (input: Name__asString__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field PageInfo.endCursor', $3$T>,
): <
  F extends (
    input: PageInfo__endCursor__param,
  ) => ConstructedField<Option<Cursor>>,
>(field: F) => F;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesWhitespaceAndString<'field PageInfo.hasNextPage', $3$T>,
): <
  F extends (input: PageInfo__hasNextPage__param) => ConstructedField<boolean>,
>(field: F) => F;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesWhitespaceAndString<'field President.NameplateControls', $3$T>,
): IdentityWithInput<President__NameplateControls__param>;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field President.Portrait', $3$T>,
): IdentityWithInput<President__Portrait__param>;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesWhitespaceAndString<'field President.RevealFunFact', $3$T>,
): IdentityWithInput<President__RevealFunFact__param>;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field President.TabTitle', $3$T>,
): DisposableIdentityWithInput<President__TabTitle__param>;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesWhitespaceAndString<'field President.ZoomControls', $3$T>,
): IdentityWithInput<President__ZoomControls__param>;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesWhitespaceAndString<'field President.ZoomablePortrait', $3$T>,
): IdentityWithInput<President__ZoomablePortrait__param>;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesWhitespaceAndString<'field President.birthplace', $3$T>,
): DisposableIdentityWithInput<President__birthplace__param>;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field President.facts', $3$T>,
): DisposableIdentityWithInput<President__facts__param>;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field President.funFact', $3$T>,
): DisposableIdentityWithInput<President__funFact__param>;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesWhitespaceAndString<'field President.isFavorite', $3$T>,
): IdentityWithInput<President__isFavorite__param>;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field President.name', $3$T>,
): <F extends (input: President__name__param) => ConstructedField<Name>>(
  field: F,
) => F;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesWhitespaceAndString<'field President.portraitCredit', $3$T>,
): <
  F extends (
    input: President__portraitCredit__param,
  ) => ConstructedField<string>,
>(field: F) => F;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesWhitespaceAndString<'field President.portraitUrl', $3$T>,
): <
  F extends (input: President__portraitUrl__param) => ConstructedField<string>,
>(field: F) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field President.zoom', $3$T>,
): IdentityWithInput<President__zoom__param>;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesWhitespaceAndString<'field Resignation.effectiveDate', $3$T>,
): <
  F extends (
    input: Resignation__effectiveDate__param,
  ) => ConstructedField<string>,
>(field: F) => F;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesWhitespaceAndString<'field Resignation.letterUrl', $3$T>,
): <
  F extends (input: Resignation__letterUrl__param) => ConstructedField<string>,
>(field: F) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Root.GalleryPage', $3$T>,
): IdentityWithInput<Root__GalleryPage__param>;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Root.LineagePage', $3$T>,
): IdentityWithInput<Root__LineagePage__param>;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesWhitespaceAndString<'field Root.MountRushmorePage', $3$T>,
): IdentityWithInput<Root__MountRushmorePage__param>;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Root.Stepper', $3$T>,
): IdentityWithInput<Root__Stepper__param>;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Root.TimelinePage', $3$T>,
): IdentityWithInput<Root__TimelinePage__param>;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Root.neighbor', $3$T>,
): <F extends (input: Root__neighbor__param) => Type0__Term>(field: F) => F;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesWhitespaceAndString<'field Root.presidentsConnection', $3$T>,
): <
  F extends (
    input: Root__presidentsConnection__param,
  ) => ItemCleanupPair<ConstructedField<Connection<Term>>>,
>(field: F) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Root.terms', $3$T>,
): <
  F extends (
    input: Root__terms__param,
  ) => ItemCleanupPair<ConstructedField<Term>>,
>(field: F) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Root.term', $3$T>,
): <F extends (input: Root__term__param) => Type0__Term>(field: F) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field String.uppercase', $3$T>,
): <F extends (input: String__uppercase__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Term.Card', $3$T>,
): IdentityWithInput<Term__Card__param>;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Term.Lineage', $3$T>,
): IdentityWithInput<Term__Lineage__param>;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Term.Nameplate', $3$T>,
): IdentityWithInput<Term__Nameplate__param>;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Term.TimelineRow', $3$T>,
): IdentityWithInput<Term__TimelineRow__param>;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Term.number', $3$T>,
): <F extends (input: Term__number__param) => ConstructedField<TermNumber>>(
  field: F,
) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Term.predecessor', $3$T>,
): <F extends (input: Term__predecessor__param) => Type0__Term>(field: F) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Term.president', $3$T>,
): <F extends (input: Term__president__param) => ConstructedField<President>>(
  field: F,
) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Term.termEnd', $3$T>,
): <F extends (input: Term__termEnd__param) => ConstructedField<TermEnd>>(
  field: F,
) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Term.yearsInOffice', $3$T>,
): <F extends (input: Term__yearsInOffice__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesWhitespaceAndString<'field<T> Connection<T>.edges', $3$T>,
): <
  F extends <T>(
    input: Connection__edges__param<T>,
  ) => ConstructedField<Edge<T>>,
>(field: F) => F;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesWhitespaceAndString<'field<T> Connection<T>.pageInfo', $3$T>,
): <
  F extends <$T>(
    input: Connection__pageInfo__param<$T>,
  ) => ConstructedField<PageInfo>,
>(field: F) => F;
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field<T> Edge<T>.node', $3$T>,
): <F extends <$2$T>(input: Edge__node__param<$2$T>) => ConstructedField<$2$T>>(
  field: F,
) => F;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesExactString<
      `
  fn(ids: Array<PresidentId>) => {
    terms(ids) {
      number
      Card
    }
  }
`,
      $3$T
    >,
): typeof loadable__32a30f608cb659a9;
export function iso<$3$T>(
  literal: $3$T & MatchesExactString<`fn() => MountRushmorePage`, $3$T>,
): typeof loadable__69e1e2a1a39aa6e7;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesExactString<
      `fn(pageSize: Number) => TimelinePage(pageSize)`,
      $3$T
    >,
): typeof loadable__3e3a43e463de91fe;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesExactString<
      `fn(termNumber: TermNumber) => GalleryPage(termNumber)`,
      $3$T
    >,
): typeof loadable__8b0f5dd4ebeb4483;
export function iso<$3$T>(
  literal:
    & $3$T
    & MatchesExactString<
      `fn(termNumber: TermNumber) => LineagePage(termNumber)`,
      $3$T
    >,
): typeof loadable__8d5045f10563d686;
export function iso(_literal: string): never {
  throw new Error(
    'iso: Unexpected invocation at runtime. Either the Babel transform was not set up, or it failed to identify this call site. Make sure it is being used verbatim as `iso`.',
  );
}
