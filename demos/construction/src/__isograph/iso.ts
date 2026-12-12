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
import type entrypoint_Query__HomePage from './Query/HomePage/entrypoint';
import type { Name__asString__param } from './Name/asString/param_type';
import type { Query__Header__param } from './Query/Header/param_type';
import type { Query__HomePage__param } from './Query/HomePage/param_type';
import type { Query__user__param } from './Query/user/param_type';
import type { String__uppercase__param } from './String/uppercase/param_type';
import type { User__bestFriend__param } from './User/bestFriend/param_type';
import type { User__bestFriendId__param } from './User/bestFriendId/param_type';
import type { User__email__param } from './User/email/param_type';
import type { User__friends__param } from './User/friends/param_type';
import type { User__name__param } from './User/name/param_type';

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
  literal: T & MatchesWhitespaceAndString<'entrypoint Query.HomePage', T>,
): typeof entrypoint_Query__HomePage;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Name.asString', T>,
): IdentityWithInputTo<Name__asString__param, typeof String__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.Header', T>,
): DisposableIdentityWithInput<Query__Header__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.HomePage', T>,
): IdentityWithInput<Query__HomePage__param>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.user', T>,
): DisposableIdentityWithInputTo<Query__user__param, typeof User__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field String.uppercase', T>,
): IdentityWithInputTo<String__uppercase__param, typeof String__entity>;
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
  literal: T & MatchesWhitespaceAndString<'field User.name', T>,
): IdentityWithInputTo<User__name__param, typeof Name__entity>;
export function iso(_literal: string): never {
  throw new Error(
    'iso: Unexpected invocation at runtime. Either the Babel transform was not set up, or it failed to identify this call site. Make sure it is being used verbatim as `iso`.',
  );
}
