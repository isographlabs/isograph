import type {
  DisposableIdentityWithInput,
  DisposableIdentityWithInputTo,
  Entity,
  IdentityWithInput,
  IdentityWithInputTo,
  MatchesWhitespaceAndString,
} from '@isograph/runtime';
import type {
  Name as Name__entity,
  StringEntity as String__entity,
  User as User__entity,
} from '../HomePage';
import type { Name__asString__param } from './Name/fields/asString/param_type';
import type entrypoint_Query__ChainPage from './Query/fields/ChainPage/entrypoint';
import type { Query__ChainPage__param } from './Query/fields/ChainPage/param_type';
import type entrypoint_Query__FriendsPage from './Query/fields/FriendsPage/entrypoint';
import type { Query__FriendsPage__param } from './Query/fields/FriendsPage/param_type';
import type { Query__Header__param } from './Query/fields/Header/param_type';
import type entrypoint_Query__HomePage from './Query/fields/HomePage/entrypoint';
import type { Query__HomePage__param } from './Query/fields/HomePage/param_type';
import type entrypoint_Query__ProfilePage from './Query/fields/ProfilePage/entrypoint';
import type { Query__ProfilePage__param } from './Query/fields/ProfilePage/param_type';
import type { Query__user__param } from './Query/fields/user/param_type';
import type { String__uppercase__param } from './String/fields/uppercase/param_type';
import type { User__ManagerChain__param } from './User/fields/ManagerChain/param_type';
import type { User__bestFriend__param } from './User/fields/bestFriend/param_type';
import type { User__bestFriendId__param } from './User/fields/bestFriendId/param_type';
import type { User__email__param } from './User/fields/email/param_type';
import type { User__friends__param } from './User/fields/friends/param_type';
import type { User__manager__param } from './User/fields/manager/param_type';
import type { User__name__param } from './User/fields/name/param_type';

export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entity Name', T>,
): Entity;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entity Query', T>,
): Entity;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entity String', T>,
): Entity;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entity User', T>,
): Entity;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Query.ChainPage', T>,
): typeof entrypoint_Query__ChainPage;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Query.FriendsPage', T>,
): typeof entrypoint_Query__FriendsPage;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Query.HomePage', T>,
): typeof entrypoint_Query__HomePage;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Query.ProfilePage', T>,
): typeof entrypoint_Query__ProfilePage;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Name.asString', T>,
): IdentityWithInputTo<Name__asString__param, typeof String__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.ChainPage', T>,
): IdentityWithInput<Query__ChainPage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.FriendsPage', T>,
): IdentityWithInput<Query__FriendsPage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.Header', T>,
): DisposableIdentityWithInput<Query__Header__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.HomePage', T>,
): IdentityWithInput<Query__HomePage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.ProfilePage', T>,
): IdentityWithInput<Query__ProfilePage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.user', T>,
): DisposableIdentityWithInputTo<Query__user__param, typeof User__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field String.uppercase', T>,
): IdentityWithInputTo<String__uppercase__param, typeof String__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field User.ManagerChain', T>,
): IdentityWithInput<User__ManagerChain__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field User.bestFriendId', T>,
): IdentityWithInputTo<User__bestFriendId__param, typeof String__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field User.bestFriend', T>,
): DisposableIdentityWithInputTo<User__bestFriend__param, typeof User__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field User.email', T>,
): IdentityWithInputTo<User__email__param, typeof String__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field User.friends', T>,
): DisposableIdentityWithInputTo<User__friends__param, typeof User__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field User.manager', T>,
): DisposableIdentityWithInputTo<User__manager__param, typeof User__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field User.name', T>,
): IdentityWithInputTo<User__name__param, typeof Name__entity>;
export function iso(_literal: string): never {
  throw new Error(
    'iso: Unexpected invocation at runtime. Either the Babel transform was not set up, or it failed to identify this call site. Make sure it is being used verbatim as `iso`.',
  );
}
