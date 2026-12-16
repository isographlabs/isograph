import type { Query as Query__entity } from '../../../../HomePage';
import type { Name__asString__constructed_field } from '../../../Name/fields/asString/output_type';
import type { President__name__constructed_field } from '../../../President/fields/name/output_type';
import type { President__yearsInOffice__constructed_field } from '../../../President/fields/yearsInOffice/output_type';
import type { Query__featuredPresident__constructed_field } from '../../../Query/fields/featuredPresident/output_type';
import type { String__uppercase__constructed_field } from '../../../String/fields/uppercase/output_type';

export type Query__Header__param = {
  readonly data: {
    readonly featuredPresident: ReturnType<
      typeof Query__featuredPresident__constructed_field.readerSelectionSet<
        unknown,
        {
          readonly name: ReturnType<
            typeof President__name__constructed_field.readerSelectionSet<
              unknown,
              {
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
              }
            >
          >;
          readonly yearsInOffice: ReturnType<
            typeof President__yearsInOffice__constructed_field.noSelectionSet
          >;
        }
      >
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof Query__entity;
};
