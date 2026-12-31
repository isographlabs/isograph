import type { ItemCleanupPair } from '@isograph/disposable-types';
import type {
  ConstructedField,
  DisposableIdentityWithInput,
  Entity,
  IdentityWithInput,
  MatchesExactString,
  MatchesWhitespaceAndString,
} from '@isograph/runtime';
import type { Name__asString__param } from './entities/Name/fields/asString/param_type';
import type { President__NameplateControls__param } from './entities/President/fields/NameplateControls/param_type';
import type { President__Portrait__param } from './entities/President/fields/Portrait/param_type';
import type { President__RevealFunFact__param } from './entities/President/fields/RevealFunFact/param_type';
import type { President__ZoomControls__param } from './entities/President/fields/ZoomControls/param_type';
import type { President__ZoomablePortrait__param } from './entities/President/fields/ZoomablePortrait/param_type';
import type { President__birthplace__param } from './entities/President/fields/birthplace/param_type';
import type { President__facts__param } from './entities/President/fields/facts/param_type';
import type { President__funFact__param } from './entities/President/fields/funFact/param_type';
import type { President__isFavorite__param } from './entities/President/fields/isFavorite/param_type';
import type { President__tabTitle__param } from './entities/President/fields/tabTitle/param_type';
import type { President__zoom__param } from './entities/President/fields/zoom/param_type';
import type { PresidentId__fetch__param } from './entities/PresidentId/fields/fetch/param_type';
import type { PresidentRef__fetch__param } from './entities/PresidentRef/fields/fetch/param_type';
import type { Root__GalleryPage__param } from './entities/Root/fields/GalleryPage/param_type';
import type { Root__LineagePage__param } from './entities/Root/fields/LineagePage/param_type';
import type { Root__MountRushmorePage__param } from './entities/Root/fields/MountRushmorePage/param_type';
import type { Root__Stepper__param } from './entities/Root/fields/Stepper/param_type';
import type { Root__TimelinePage__param } from './entities/Root/fields/TimelinePage/param_type';
import type { Root__VicePresidentsPage__param } from './entities/Root/fields/VicePresidentsPage/param_type';
import type { Root__neighbor__param } from './entities/Root/fields/neighbor/param_type';
import type { Root__presidents__param } from './entities/Root/fields/presidents/param_type';
import type { Root__presidentsConnection__param } from './entities/Root/fields/presidentsConnection/param_type';
import type { Root__term__param } from './entities/Root/fields/term/param_type';
import type { SillyPet__greeting__param } from './entities/SillyPet/fields/greeting/param_type';
import type { String__uppercase__param } from './entities/String/fields/uppercase/param_type';
import type { Term__Card__param } from './entities/Term/fields/Card/param_type';
import type { Term__Lineage__param } from './entities/Term/fields/Lineage/param_type';
import type { Term__Nameplate__param } from './entities/Term/fields/Nameplate/param_type';
import type { Term__TimelineRow__param } from './entities/Term/fields/TimelineRow/param_type';
import type { Term__predecessor__param } from './entities/Term/fields/predecessor/param_type';
import type { Term__yearsInOffice__param } from './entities/Term/fields/yearsInOffice/param_type';
import type { TermId__fetch__param } from './entities/TermId/fields/fetch/param_type';
import type { TermRef__fetch__param } from './entities/TermRef/fields/fetch/param_type';
import type { VicePresident__Nameplate__param } from './entities/VicePresident/fields/Nameplate/param_type';
import type { VicePresident__RevealHomeState__param } from './entities/VicePresident/fields/RevealHomeState/param_type';
import type { every_type__luckyNumber__param } from './every_type/fields/luckyNumber/param_type';
import type loadable__0e3b3cbaf1cd6076 from './loadables/0e3b3cbaf1cd6076/loadable';
import type loadable__5be8c618c78dd44f from './loadables/5be8c618c78dd44f/loadable';
import type loadable__69e1e2a1a39aa6e7 from './loadables/69e1e2a1a39aa6e7/loadable';
import type loadable__a4b0d1db8a8664b6 from './loadables/a4b0d1db8a8664b6/loadable';
import type loadable__e3bb69b76968bc17 from './loadables/e3bb69b76968bc17/loadable';
import type loadable__f88bb2b4c2eedcab from './loadables/f88bb2b4c2eedcab/loadable';
import type { Connection, Option, President, Term } from './types';

type Type0__President = ItemCleanupPair<ConstructedField<President>>;
type Type1__Term = ItemCleanupPair<ConstructedField<Option<Term>>>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'entity ResponseCache', $T>,
): Entity;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Name.asString', $T>,
): <F extends (input: Name__asString__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<$T>(
  literal:
    & $T
    & MatchesWhitespaceAndString<'field President.NameplateControls', $T>,
): IdentityWithInput<President__NameplateControls__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field President.Portrait', $T>,
): IdentityWithInput<President__Portrait__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field President.RevealFunFact', $T>,
): IdentityWithInput<President__RevealFunFact__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field President.ZoomControls', $T>,
): IdentityWithInput<President__ZoomControls__param>;
export function iso<$T>(
  literal:
    & $T
    & MatchesWhitespaceAndString<'field President.ZoomablePortrait', $T>,
): IdentityWithInput<President__ZoomablePortrait__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field President.birthplace', $T>,
): DisposableIdentityWithInput<President__birthplace__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field President.facts', $T>,
): DisposableIdentityWithInput<President__facts__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field President.funFact', $T>,
): DisposableIdentityWithInput<President__funFact__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field President.isFavorite', $T>,
): IdentityWithInput<President__isFavorite__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field President.tabTitle', $T>,
): DisposableIdentityWithInput<President__tabTitle__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field President.zoom', $T>,
): IdentityWithInput<President__zoom__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field PresidentId.fetch', $T>,
): <F extends (input: PresidentId__fetch__param) => Type0__President>(
  field: F,
) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field PresidentRef.fetch', $T>,
): <
  F extends (input: PresidentRef__fetch__param) => ConstructedField<President>,
>(field: F) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Root.GalleryPage', $T>,
): IdentityWithInput<Root__GalleryPage__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Root.LineagePage', $T>,
): IdentityWithInput<Root__LineagePage__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Root.MountRushmorePage', $T>,
): IdentityWithInput<Root__MountRushmorePage__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Root.Stepper', $T>,
): IdentityWithInput<Root__Stepper__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Root.TimelinePage', $T>,
): IdentityWithInput<Root__TimelinePage__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Root.VicePresidentsPage', $T>,
): IdentityWithInput<Root__VicePresidentsPage__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Root.neighbor', $T>,
): <F extends (input: Root__neighbor__param) => Type1__Term>(field: F) => F;
export function iso<$T>(
  literal:
    & $T
    & MatchesWhitespaceAndString<'field Root.presidentsConnection', $T>,
): <
  F extends (
    input: Root__presidentsConnection__param,
  ) => ItemCleanupPair<ConstructedField<Connection<Term>>>,
>(field: F) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Root.presidents', $T>,
): <F extends (input: Root__presidents__param) => Type0__President>(
  field: F,
) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Root.term', $T>,
): <F extends (input: Root__term__param) => Type1__Term>(field: F) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field SillyPet.greeting', $T>,
): IdentityWithInput<SillyPet__greeting__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field String.uppercase', $T>,
): <F extends (input: String__uppercase__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Term.Card', $T>,
): IdentityWithInput<Term__Card__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Term.Lineage', $T>,
): IdentityWithInput<Term__Lineage__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Term.Nameplate', $T>,
): IdentityWithInput<Term__Nameplate__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Term.TimelineRow', $T>,
): IdentityWithInput<Term__TimelineRow__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Term.predecessor', $T>,
): <F extends (input: Term__predecessor__param) => Type1__Term>(field: F) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Term.yearsInOffice', $T>,
): <F extends (input: Term__yearsInOffice__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field TermId.fetch', $T>,
): <
  F extends (
    input: TermId__fetch__param,
  ) => ItemCleanupPair<ConstructedField<Term>>,
>(field: F) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field TermRef.fetch', $T>,
): <F extends (input: TermRef__fetch__param) => ConstructedField<Term>>(
  field: F,
) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field VicePresident.Nameplate', $T>,
): IdentityWithInput<VicePresident__Nameplate__param>;
export function iso<$T>(
  literal:
    & $T
    & MatchesWhitespaceAndString<'field VicePresident.RevealHomeState', $T>,
): IdentityWithInput<VicePresident__RevealHomeState__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field<T> T.luckyNumber', $T>,
): <F extends <T>(input: every_type__luckyNumber__param<T>) => unknown>(
  field: F,
) => F;
export function iso<$T>(
  literal:
    & $T
    & MatchesExactString<
      `
        fn(id: String) => VicePresidentsPage(id)
      `,
      $T
    >,
): typeof loadable__a4b0d1db8a8664b6;
export function iso<$T>(
  literal:
    & $T
    & MatchesExactString<
      `
        fn(pageSize: Number) => TimelinePage(pageSize)
      `,
      $T
    >,
): typeof loadable__f88bb2b4c2eedcab;
export function iso<$T>(
  literal:
    & $T
    & MatchesExactString<
      `
        fn(termId: TermId) => GalleryPage(termId)
      `,
      $T
    >,
): typeof loadable__5be8c618c78dd44f;
export function iso<$T>(
  literal:
    & $T
    & MatchesExactString<
      `
        fn(termId: TermId) => LineagePage(termId)
      `,
      $T
    >,
): typeof loadable__0e3b3cbaf1cd6076;
export function iso<$T>(
  literal:
    & $T
    & MatchesExactString<
      `
  // The list waits for one request, and each Card then requests its president.
  fn(ids: Array<PresidentId>) => {
    presidents(ids) {
      terms {
        fetch {
          Card
        }
      }
    }
  }
`,
      $T
    >,
): typeof loadable__e3bb69b76968bc17;
export function iso<$T>(
  literal: $T & MatchesExactString<`fn() => MountRushmorePage`, $T>,
): typeof loadable__69e1e2a1a39aa6e7;
export function iso(_literal: string): never {
  throw new Error(
    'iso: Unexpected invocation at runtime. Either the Babel transform was not set up, or it failed to identify this call site. Make sure it is being used verbatim as `iso`.',
  );
}
