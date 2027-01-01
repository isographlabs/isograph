import type { ItemCleanupPair } from '@isograph/disposable-types';
import type {
  ConstructedField,
  DisposableIdentityWithInput,
  Entity,
  IdentityWithInput,
  MatchesExactString,
  MatchesWhitespaceAndString,
  ReadonlyCell,
} from '@isograph/runtime';
import type { Name__asString__param } from './entities/Name/fields/asString/param_type';
import type { President__Biography__param } from './entities/President/fields/Biography/param_type';
import type { President__BiographySection__param } from './entities/President/fields/BiographySection/param_type';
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
import type { President__toggleFavorite__param } from './entities/President/fields/toggleFavorite/param_type';
import type { President__zoom__param } from './entities/President/fields/zoom/param_type';
import type { PresidentId__fetch__param } from './entities/PresidentId/fields/fetch/param_type';
import type { PresidentRef__fetch__param } from './entities/PresidentRef/fields/fetch/param_type';
import type { Root__GalleryPage__param } from './entities/Root/fields/GalleryPage/param_type';
import type { Root__LineagePage__param } from './entities/Root/fields/LineagePage/param_type';
import type { Root__MountRushmorePage__param } from './entities/Root/fields/MountRushmorePage/param_type';
import type { Root__Stepper__param } from './entities/Root/fields/Stepper/param_type';
import type { Root__TimelinePage__param } from './entities/Root/fields/TimelinePage/param_type';
import type { Root__neighbor__param } from './entities/Root/fields/neighbor/param_type';
import type { Root__presidents__param } from './entities/Root/fields/presidents/param_type';
import type { Root__presidentsConnection__param } from './entities/Root/fields/presidentsConnection/param_type';
import type { Root__term__param } from './entities/Root/fields/term/param_type';
import type { SillyPet__greeting__param } from './entities/SillyPet/fields/greeting/param_type';
import type { SillyPet__mood__param } from './entities/SillyPet/fields/mood/param_type';
import type { String__uppercase__param } from './entities/String/fields/uppercase/param_type';
import type { Term__Card__param } from './entities/Term/fields/Card/param_type';
import type { Term__Lineage__param } from './entities/Term/fields/Lineage/param_type';
import type { Term__Nameplate__param } from './entities/Term/fields/Nameplate/param_type';
import type { Term__TimelineRow__param } from './entities/Term/fields/TimelineRow/param_type';
import type { Term__predecessor__param } from './entities/Term/fields/predecessor/param_type';
import type { Term__yearsInOffice__param } from './entities/Term/fields/yearsInOffice/param_type';
import type { TermId__fetch__param } from './entities/TermId/fields/fetch/param_type';
import type { TermRef__FavoriteCard__param } from './entities/TermRef/fields/FavoriteCard/param_type';
import type { TermRef__fetch__param } from './entities/TermRef/fields/fetch/param_type';
import type { every_type__luckyNumber__param } from './every_type/fields/luckyNumber/param_type';
import type loadable__08c2036814789e76 from './loadables/08c2036814789e76/loadable';
import type loadable__108f2bd260eae3c5 from './loadables/108f2bd260eae3c5/loadable';
import type loadable__2a507b3e32437ff5 from './loadables/2a507b3e32437ff5/loadable';
import type loadable__3e3a43e463de91fe from './loadables/3e3a43e463de91fe/loadable';
import type loadable__69e1e2a1a39aa6e7 from './loadables/69e1e2a1a39aa6e7/loadable';
import type {
  Async,
  Connection,
  Facts,
  Option,
  President,
  PresidentList,
  Result,
  SillyFood,
  SillyMood,
  Term,
} from './types';

type Type0__Result = ItemCleanupPair<
  ConstructedField<ReadonlyCell<Async<Result<string>>>>
>;
type Type1__President = ConstructedField<
  ReadonlyCell<Async<Result<President>>>
>;
type Type2__Term = ItemCleanupPair<
  ConstructedField<ReadonlyCell<Async<Result<Option<Term>>>>>
>;
type Type3__Term = ConstructedField<ReadonlyCell<Async<Result<Term>>>>;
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
    & MatchesWhitespaceAndString<'field President.BiographySection', $T>,
): IdentityWithInput<President__BiographySection__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field President.Biography', $T>,
): <F extends (input: President__Biography__param) => unknown>(
  field:
    & F
    & (F extends
      ((
        input: President__Biography__param,
      ) => ConstructedField<ReadonlyCell<Async<Result<any>>>>) ? unknown
      : (
        input: President__Biography__param,
      ) => ConstructedField<ReadonlyCell<Async<Result<unknown>>>>),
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
): <F extends (input: President__birthplace__param) => Type0__Result>(
  field: F,
) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field President.facts', $T>,
): <
  F extends (
    input: President__facts__param,
  ) => ItemCleanupPair<ConstructedField<ReadonlyCell<Async<Result<Facts>>>>>,
>(field: F) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field President.funFact', $T>,
): <F extends (input: President__funFact__param) => Type0__Result>(
  field: F,
) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field President.isFavorite', $T>,
): <
  F extends (
    input: President__isFavorite__param,
  ) => ConstructedField<ReadonlyCell<boolean>>,
>(field: F) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field President.tabTitle', $T>,
): DisposableIdentityWithInput<President__tabTitle__param>;
export function iso<$T>(
  literal:
    & $T
    & MatchesWhitespaceAndString<'field President.toggleFavorite', $T>,
): IdentityWithInput<President__toggleFavorite__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field President.zoom', $T>,
): IdentityWithInput<President__zoom__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field PresidentId.fetch', $T>,
): <
  F extends (
    input: PresidentId__fetch__param,
  ) => ItemCleanupPair<Type1__President>,
>(field: F) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field PresidentRef.fetch', $T>,
): <F extends (input: PresidentRef__fetch__param) => Type1__President>(
  field: F,
) => F;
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
  literal: $T & MatchesWhitespaceAndString<'field Root.neighbor', $T>,
): <F extends (input: Root__neighbor__param) => Type2__Term>(field: F) => F;
export function iso<$T>(
  literal:
    & $T
    & MatchesWhitespaceAndString<'field Root.presidentsConnection', $T>,
): <
  F extends (
    input: Root__presidentsConnection__param,
  ) => ItemCleanupPair<
    ConstructedField<ReadonlyCell<Async<Result<Connection<Term>>>>>
  >,
>(field: F) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Root.presidents', $T>,
): <
  F extends (
    input: Root__presidents__param,
  ) => ItemCleanupPair<
    ConstructedField<ReadonlyCell<Async<Result<PresidentList>>>>
  >,
>(field: F) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Root.term', $T>,
): <F extends (input: Root__term__param) => Type2__Term>(field: F) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field SillyPet.greeting', $T>,
): IdentityWithInput<SillyPet__greeting__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field SillyPet.mood', $T>,
): <
  F extends (
    input: SillyPet__mood__param,
  ) => ConstructedField<SillyMood<SillyFood>>,
>(field: F) => F;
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
): <F extends (input: Term__predecessor__param) => Type2__Term>(field: F) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field Term.yearsInOffice', $T>,
): <F extends (input: Term__yearsInOffice__param) => ConstructedField<string>>(
  field: F,
) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field TermId.fetch', $T>,
): <F extends (input: TermId__fetch__param) => ItemCleanupPair<Type3__Term>>(
  field: F,
) => F;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field TermRef.FavoriteCard', $T>,
): IdentityWithInput<TermRef__FavoriteCard__param>;
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field TermRef.fetch', $T>,
): <F extends (input: TermRef__fetch__param) => Type3__Term>(field: F) => F;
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
  // The list waits for one request, and each Card then requests its president.
  fn(ids: Array<PresidentId>) => Cell* Async* Result* {
    presidents(ids) {
      presidents {
        terms {
          FavoriteCard
        }
      }
    }
  }
`,
      $T
    >,
): typeof loadable__2a507b3e32437ff5;
export function iso<$T>(
  literal: $T & MatchesExactString<`fn() => MountRushmorePage`, $T>,
): typeof loadable__69e1e2a1a39aa6e7;
export function iso<$T>(
  literal:
    & $T
    & MatchesExactString<`fn(pageSize: Number) => TimelinePage(pageSize)`, $T>,
): typeof loadable__3e3a43e463de91fe;
export function iso<$T>(
  literal:
    & $T
    & MatchesExactString<`fn(termId: TermId) => GalleryPage(termId)`, $T>,
): typeof loadable__108f2bd260eae3c5;
export function iso<$T>(
  literal:
    & $T
    & MatchesExactString<`fn(termId: TermId) => LineagePage(termId)`, $T>,
): typeof loadable__08c2036814789e76;
export function iso(_literal: string): never {
  throw new Error(
    'iso: Unexpected invocation at runtime. Either the Babel transform was not set up, or it failed to identify this call site. Make sure it is being used verbatim as `iso`.',
  );
}
