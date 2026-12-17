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
import type { President__Stepper__param } from './President/fields/Stepper/param_type';
import type { President__TabTitle__param } from './President/fields/TabTitle/param_type';
import type { President__name__param } from './President/fields/name/param_type';
import type { President__number__param } from './President/fields/number/param_type';
import type { President__portraitCredit__param } from './President/fields/portraitCredit/param_type';
import type { President__portraitUrl__param } from './President/fields/portraitUrl/param_type';
import type { President__predecessor__param } from './President/fields/predecessor/param_type';
import type { President__successor__param } from './President/fields/successor/param_type';
import type { President__yearsInOffice__param } from './President/fields/yearsInOffice/param_type';
import type entrypoint_Query__GalleryPage from './Query/fields/GalleryPage/entrypoint';
import type { Query__GalleryPage__param } from './Query/fields/GalleryPage/param_type';
import type entrypoint_Query__LineagePage from './Query/fields/LineagePage/entrypoint';
import type { Query__LineagePage__param } from './Query/fields/LineagePage/param_type';
import type entrypoint_Query__MountRushmorePage from './Query/fields/MountRushmorePage/entrypoint';
import type { Query__MountRushmorePage__param } from './Query/fields/MountRushmorePage/param_type';
import type { Query__president__param } from './Query/fields/president/param_type';
import type { Query__president__parameters } from './Query/fields/president/parameters_type';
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
  literal: T & MatchesWhitespaceAndString<'entity Query', T>,
): Entity;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entity String', T>,
): Entity;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Query.GalleryPage', T>,
): typeof entrypoint_Query__GalleryPage;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Query.LineagePage', T>,
): typeof entrypoint_Query__LineagePage;
export function iso<T>(
  literal:
    & T
    & MatchesWhitespaceAndString<'entrypoint Query.MountRushmorePage', T>,
): typeof entrypoint_Query__MountRushmorePage;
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
  literal: T & MatchesWhitespaceAndString<'field President.Stepper', T>,
): IdentityWithInput<President__Stepper__param>;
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
  literal: T & MatchesWhitespaceAndString<'field President.successor', T>,
): DisposableIdentityWithInputTo<
  President__successor__param,
  typeof President__entity
>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.yearsInOffice', T>,
): IdentityWithInputTo<President__yearsInOffice__param, typeof String__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.GalleryPage', T>,
): IdentityWithInput<Query__GalleryPage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.LineagePage', T>,
): IdentityWithInput<Query__LineagePage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.MountRushmorePage', T>,
): CheckedArguments<
  IdentityWithInput<Query__MountRushmorePage__param>,
  | ArgumentMismatch<
    3,
    Query__president__parameters[0],
    'president(3): 3 does not fit number'
  >
  | ArgumentMismatch<
    16,
    Query__president__parameters[0],
    'president(16): 16 does not fit number'
  >
  | ArgumentMismatch<
    26,
    Query__president__parameters[0],
    'president(26): 26 does not fit number'
  >
  | ArgumentMismatch<
    1,
    Query__president__parameters[0],
    'president(1): 1 does not fit number'
  >
>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.president', T>,
): DisposableIdentityWithInputTo<
  Query__president__param,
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
