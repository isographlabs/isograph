import type {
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
} from '../HomePage';
import type { Name__asString__param } from './Name/fields/asString/param_type';
import type { President__PredecessorChain__param } from './President/fields/PredecessorChain/param_type';
import type { President__name__param } from './President/fields/name/param_type';
import type { President__number__param } from './President/fields/number/param_type';
import type { President__othersOnMountRushmore__param } from './President/fields/othersOnMountRushmore/param_type';
import type { President__predecessor__param } from './President/fields/predecessor/param_type';
import type { President__yearsInOffice__param } from './President/fields/yearsInOffice/param_type';
import type entrypoint_Query__ChainPage from './Query/fields/ChainPage/entrypoint';
import type { Query__ChainPage__param } from './Query/fields/ChainPage/param_type';
import type { Query__Header__param } from './Query/fields/Header/param_type';
import type entrypoint_Query__HomePage from './Query/fields/HomePage/entrypoint';
import type { Query__HomePage__param } from './Query/fields/HomePage/param_type';
import type entrypoint_Query__MountRushmorePage from './Query/fields/MountRushmorePage/entrypoint';
import type { Query__MountRushmorePage__param } from './Query/fields/MountRushmorePage/param_type';
import type entrypoint_Query__ProfilePage from './Query/fields/ProfilePage/entrypoint';
import type { Query__ProfilePage__param } from './Query/fields/ProfilePage/param_type';
import type { Query__featuredPresident__param } from './Query/fields/featuredPresident/param_type';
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
  literal: T & MatchesWhitespaceAndString<'entrypoint Query.ChainPage', T>,
): typeof entrypoint_Query__ChainPage;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Query.HomePage', T>,
): typeof entrypoint_Query__HomePage;
export function iso<T>(
  literal:
    & T
    & MatchesWhitespaceAndString<'entrypoint Query.MountRushmorePage', T>,
): typeof entrypoint_Query__MountRushmorePage;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Query.ProfilePage', T>,
): typeof entrypoint_Query__ProfilePage;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Name.asString', T>,
): IdentityWithInputTo<Name__asString__param, typeof String__entity>;
export function iso<T>(
  literal:
    & T
    & MatchesWhitespaceAndString<'field President.PredecessorChain', T>,
): IdentityWithInput<President__PredecessorChain__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.name', T>,
): IdentityWithInputTo<President__name__param, typeof Name__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field President.number', T>,
): IdentityWithInputTo<President__number__param, typeof Int__entity>;
export function iso<T>(
  literal:
    & T
    & MatchesWhitespaceAndString<'field President.othersOnMountRushmore', T>,
): DisposableIdentityWithInputTo<
  President__othersOnMountRushmore__param,
  typeof President__entity
>;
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
  literal: T & MatchesWhitespaceAndString<'field Query.ChainPage', T>,
): IdentityWithInput<Query__ChainPage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.Header', T>,
): DisposableIdentityWithInput<Query__Header__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.HomePage', T>,
): IdentityWithInput<Query__HomePage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.MountRushmorePage', T>,
): IdentityWithInput<Query__MountRushmorePage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.ProfilePage', T>,
): IdentityWithInput<Query__ProfilePage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.featuredPresident', T>,
): DisposableIdentityWithInputTo<
  Query__featuredPresident__param,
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
