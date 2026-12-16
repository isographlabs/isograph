import type { Query as Query__entity } from '../../../../HomePage';
import type { Query__Header__output_type } from '../../../Query/fields/Header/output_type';
import type { Query__user__constructed_field } from '../../../Query/fields/user/output_type';
import type { User__bestFriend__constructed_field } from '../../../User/fields/bestFriend/output_type';
import type { User__email__constructed_field } from '../../../User/fields/email/output_type';
import type { User__friends__constructed_field } from '../../../User/fields/friends/output_type';
import type { User__name__constructed_field } from '../../../User/fields/name/output_type';

export type Query__FriendsPage__param = {
  readonly data: {
    readonly Header: Query__Header__output_type;
    readonly user: ReturnType<
      typeof Query__user__constructed_field.readerSelectionSet<unknown, {
        readonly friends: ReturnType<
          typeof User__friends__constructed_field.readerSelectionSet<unknown, {
            readonly name: ReturnType<
              typeof User__name__constructed_field.noSelectionSet
            >;
            readonly email: ReturnType<
              typeof User__email__constructed_field.noSelectionSet
            >;
            readonly bestFriend: ReturnType<
              typeof User__bestFriend__constructed_field.readerSelectionSet<
                unknown,
                {
                  readonly name: ReturnType<
                    typeof User__name__constructed_field.noSelectionSet
                  >;
                }
              >
            >;
          }>
        >;
      }>
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof Query__entity;
};
