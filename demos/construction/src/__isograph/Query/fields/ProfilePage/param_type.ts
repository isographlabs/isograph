import type { Query as Query__entity } from '../../../../HomePage';
import type { Name__asString__constructed_field } from '../../../Name/fields/asString/output_type';
import type { Query__Header__output_type } from '../../../Query/fields/Header/output_type';
import type { Query__user__constructed_field } from '../../../Query/fields/user/output_type';
import type { String__uppercase__constructed_field } from '../../../String/fields/uppercase/output_type';
import type { User__bestFriend__constructed_field } from '../../../User/fields/bestFriend/output_type';
import type { User__email__constructed_field } from '../../../User/fields/email/output_type';
import type { User__name__constructed_field } from '../../../User/fields/name/output_type';

export type Query__ProfilePage__param = {
  readonly data: {
    readonly Header: Query__Header__output_type;
    readonly user: ReturnType<
      typeof Query__user__constructed_field.readerSelectionSet<unknown, {
        readonly bestFriend: ReturnType<
          typeof User__bestFriend__constructed_field.readerSelectionSet<
            unknown,
            {
              readonly email: ReturnType<
                typeof User__email__constructed_field.noSelectionSet
              >;
              readonly name: ReturnType<
                typeof User__name__constructed_field.noSelectionSet
              >;
            }
          >
        >;
        readonly email: ReturnType<
          typeof User__email__constructed_field.noSelectionSet
        >;
        readonly fullName: ReturnType<
          typeof User__name__constructed_field.noSelectionSet
        >;
        readonly hasBestFriend: ReturnType<
          typeof User__bestFriend__constructed_field.noSelectionSet
        >;
        readonly shouted: ReturnType<
          typeof User__name__constructed_field.readerSelectionSet<unknown, {
            readonly asString: ReturnType<
              typeof Name__asString__constructed_field.readerSelectionSet<
                unknown,
                {
                  readonly uppercase: ReturnType<
                    typeof String__uppercase__constructed_field.noSelectionSet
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
