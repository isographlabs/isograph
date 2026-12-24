import type { ItemCleanupPair } from '@isograph/disposable-types';
import type {
  ConstructedField,
  DisposableIdentityWithInput,
  IdentityWithInput,
  MatchesExactString,
  MatchesWhitespaceAndString,
} from '@isograph/runtime';
import type { Name__asString__param } from './Name/fields/asString/param_type';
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
import type { President__zoom__param } from './President/fields/zoom/param_type';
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
import type { Term__predecessor__param } from './Term/fields/predecessor/param_type';
import type { Term__yearsInOffice__param } from './Term/fields/yearsInOffice/param_type';
import type loadable__32a30f608cb659a9 from './loadables/32a30f608cb659a9/loadable';
import type loadable__3e3a43e463de91fe from './loadables/3e3a43e463de91fe/loadable';
import type loadable__69e1e2a1a39aa6e7 from './loadables/69e1e2a1a39aa6e7/loadable';
import type loadable__8b0f5dd4ebeb4483 from './loadables/8b0f5dd4ebeb4483/loadable';
import type loadable__8d5045f10563d686 from './loadables/8d5045f10563d686/loadable';
import type { Connection, Option, Term } from './types';

type Type0__Term = ItemCleanupPair<ConstructedField<Option<Term>>>;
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
  literal: T & MatchesWhitespaceAndString<'field President.RevealFunFact', T>,
): IdentityWithInput<President__RevealFunFact__param>;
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
  literal: T & MatchesWhitespaceAndString<'field President.birthplace', T>,
): DisposableIdentityWithInput<President__birthplace__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.facts', T>,
): DisposableIdentityWithInput<President__facts__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.funFact', T>,
): DisposableIdentityWithInput<President__funFact__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.isFavorite', T>,
): IdentityWithInput<President__isFavorite__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.zoom', T>,
): IdentityWithInput<President__zoom__param>;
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
  literal: T & MatchesWhitespaceAndString<'field Root.TimelinePage', T>,
): IdentityWithInput<Root__TimelinePage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.neighbor', T>,
): <F extends (input: Root__neighbor__param) => Type0__Term>(field: F) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.presidentsConnection', T>,
): <
  F extends (
    input: Root__presidentsConnection__param,
  ) => ItemCleanupPair<ConstructedField<Connection<Term>>>,
>(field: F) => F;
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
  literal: T & MatchesWhitespaceAndString<'field Term.TimelineRow', T>,
): IdentityWithInput<Term__TimelineRow__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Term.predecessor', T>,
): <F extends (input: Term__predecessor__param) => Type0__Term>(field: F) => F;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Term.yearsInOffice', T>,
): <F extends (input: Term__yearsInOffice__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<T>(
  literal:
    & T
    & MatchesExactString<
      `
  fn(ids: Array<PresidentId>) => {
    terms(ids) {
      number
      Card
    }
  }
`,
      T
    >,
): typeof loadable__32a30f608cb659a9;
export function iso<T>(
  literal: T & MatchesExactString<`fn() => MountRushmorePage`, T>,
): typeof loadable__69e1e2a1a39aa6e7;
export function iso<T>(
  literal:
    & T
    & MatchesExactString<`fn(pageSize: Number) => TimelinePage(pageSize)`, T>,
): typeof loadable__3e3a43e463de91fe;
export function iso<T>(
  literal:
    & T
    & MatchesExactString<
      `fn(termNumber: TermNumber) => GalleryPage(termNumber)`,
      T
    >,
): typeof loadable__8b0f5dd4ebeb4483;
export function iso<T>(
  literal:
    & T
    & MatchesExactString<
      `fn(termNumber: TermNumber) => LineagePage(termNumber)`,
      T
    >,
): typeof loadable__8d5045f10563d686;
export function iso(_literal: string): never {
  throw new Error(
    'iso: Unexpected invocation at runtime. Either the Babel transform was not set up, or it failed to identify this call site. Make sure it is being used verbatim as `iso`.',
  );
}
