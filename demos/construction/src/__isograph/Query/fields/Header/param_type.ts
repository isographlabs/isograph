import type { Query as Query__entity } from '../../../../HomePage';
import type { Name__asString__constructed_field } from '../../../Name/fields/asString/output_type';
import type { Query__user__constructed_field } from '../../../Query/fields/user/output_type';
import type { String__uppercase__constructed_field } from '../../../String/fields/uppercase/output_type';
import type { User__email__constructed_field } from '../../../User/fields/email/output_type';
import type { User__name__constructed_field } from '../../../User/fields/name/output_type';

export type Query__Header__param = {
  readonly data: {
    readonly user: ReturnType<
      typeof Query__user__constructed_field.readerSelectionSet<unknown, {
        readonly email: ReturnType<
          typeof User__email__constructed_field.noSelectionSet
        >;
        readonly name: ReturnType<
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
