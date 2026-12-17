import type {
  ArgumentMismatch,
  CheckedArguments,
  DisposableIdentityWithInput,
  DisposableIdentityWithInputTo,
  Entity,
  IdentityWithInput,
  IdentityWithInputTo,
  MatchesWhitespaceAndString,
} from '@isograph/runtime';
import type {
  Int as Int__entity,
  Name as Name__entity,
  President as President__entity,
  StringEntity as String__entity,
} from '../data-layer/entities';
import type { Name__asString__param } from './Name/fields/asString/param_type';
import type { President__Card__param } from './President/fields/Card/param_type';
import type { President__Lineage__param } from './President/fields/Lineage/param_type';
import type { President__Nameplate__param } from './President/fields/Nameplate/param_type';
import type { President__Portrait__param } from './President/fields/Portrait/param_type';
import type { President__TabTitle__param } from './President/fields/TabTitle/param_type';
import type { President__name__param } from './President/fields/name/param_type';
import type { President__number__param } from './President/fields/number/param_type';
import type { President__portraitCredit__param } from './President/fields/portraitCredit/param_type';
import type { President__portraitUrl__param } from './President/fields/portraitUrl/param_type';
import type { President__predecessor__param } from './President/fields/predecessor/param_type';
import type { President__yearsInOffice__param } from './President/fields/yearsInOffice/param_type';
import type entrypoint_Root__GalleryPage from './Root/fields/GalleryPage/entrypoint';
import type { Root__GalleryPage__param } from './Root/fields/GalleryPage/param_type';
import type entrypoint_Root__LineagePage from './Root/fields/LineagePage/entrypoint';
import type { Root__LineagePage__param } from './Root/fields/LineagePage/param_type';
import type entrypoint_Root__MountRushmorePage from './Root/fields/MountRushmorePage/entrypoint';
import type { Root__MountRushmorePage__param } from './Root/fields/MountRushmorePage/param_type';
import type entrypoint_Root__PresidentsPage from './Root/fields/PresidentsPage/entrypoint';
import type { Root__PresidentsPage__param } from './Root/fields/PresidentsPage/param_type';
import type { Root__Stepper__param } from './Root/fields/Stepper/param_type';
import type { Root__predecessor__param } from './Root/fields/predecessor/param_type';
import type { Root__president__param } from './Root/fields/president/param_type';
import type { Root__president__parameters } from './Root/fields/president/parameters_type';
import type { Root__presidents__param } from './Root/fields/presidents/param_type';
import type { Root__presidents__parameters } from './Root/fields/presidents/parameters_type';
import type { Root__presidentsLink__param } from './Root/fields/presidentsLink/param_type';
import type { Root__presidentsLink__parameters } from './Root/fields/presidentsLink/parameters_type';
import type { Root__successor__param } from './Root/fields/successor/param_type';
import type { String__uppercase__param } from './String/fields/uppercase/param_type';

export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entity Int', T>,
): Entity;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entity Name', T>,
): Entity;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entity President', T>,
): Entity;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entity Root', T>,
): Entity;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entity String', T>,
): Entity;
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
  literal: T & MatchesWhitespaceAndString<'entrypoint Root.PresidentsPage', T>,
): typeof entrypoint_Root__PresidentsPage;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Name.asString', T>,
): IdentityWithInputTo<Name__asString__param, typeof String__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.Card', T>,
): IdentityWithInput<President__Card__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.Lineage', T>,
): IdentityWithInput<President__Lineage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.Nameplate', T>,
): IdentityWithInput<President__Nameplate__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.Portrait', T>,
): IdentityWithInput<President__Portrait__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.TabTitle', T>,
): DisposableIdentityWithInput<President__TabTitle__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.name', T>,
): IdentityWithInputTo<President__name__param, typeof Name__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.number', T>,
): IdentityWithInputTo<President__number__param, typeof Int__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.portraitCredit', T>,
): IdentityWithInputTo<President__portraitCredit__param, typeof String__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.portraitUrl', T>,
): IdentityWithInputTo<President__portraitUrl__param, typeof String__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.predecessor', T>,
): DisposableIdentityWithInputTo<
  President__predecessor__param,
  typeof President__entity
>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.yearsInOffice', T>,
): IdentityWithInputTo<President__yearsInOffice__param, typeof String__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.GalleryPage', T>,
): IdentityWithInput<Root__GalleryPage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.LineagePage', T>,
): IdentityWithInput<Root__LineagePage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.MountRushmorePage', T>,
): CheckedArguments<
  IdentityWithInput<Root__MountRushmorePage__param>,
  | ArgumentMismatch<
    3,
    Root__president__parameters[0],
    'president(3): 3 does not fit number'
  >
  | ArgumentMismatch<
    16,
    Root__president__parameters[0],
    'president(16): 16 does not fit number'
  >
  | ArgumentMismatch<
    26,
    Root__president__parameters[0],
    'president(26): 26 does not fit number'
  >
  | ArgumentMismatch<
    1,
    Root__president__parameters[0],
    'president(1): 1 does not fit number'
  >
>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.PresidentsPage', T>,
): CheckedArguments<
  IdentityWithInput<Root__PresidentsPage__param>,
  | ArgumentMismatch<
    10,
    Root__presidents__parameters[0],
    'presidents(10): 10 does not fit first'
  >
  | ArgumentMismatch<
    10,
    Root__presidentsLink__parameters[0],
    'presidentsLink(10): 10 does not fit first'
  >
>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.Stepper', T>,
): IdentityWithInput<Root__Stepper__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.predecessor', T>,
): DisposableIdentityWithInputTo<
  Root__predecessor__param,
  typeof President__entity
>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.presidentsLink', T>,
): DisposableIdentityWithInputTo<
  Root__presidentsLink__param,
  typeof President__entity
>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.presidents', T>,
): DisposableIdentityWithInputTo<
  Root__presidents__param,
  typeof President__entity
>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.president', T>,
): DisposableIdentityWithInputTo<
  Root__president__param,
  typeof President__entity
>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Root.successor', T>,
): DisposableIdentityWithInputTo<
  Root__successor__param,
  typeof President__entity
>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field String.uppercase', T>,
): IdentityWithInputTo<String__uppercase__param, typeof String__entity>;
export function iso(_literal: string): never {
  throw new Error(
    'iso: Unexpected invocation at runtime. Either the Babel transform was not set up, or it failed to identify this call site. Make sure it is being used verbatim as `iso`.',
  );
}
