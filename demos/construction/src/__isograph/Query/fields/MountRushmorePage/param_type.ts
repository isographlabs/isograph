import type { Query as Query__entity } from '../../../../HomePage';
import type { President__name__constructed_field } from '../../../President/fields/name/output_type';
import type { President__othersOnMountRushmore__constructed_field } from '../../../President/fields/othersOnMountRushmore/output_type';
import type { President__predecessor__constructed_field } from '../../../President/fields/predecessor/output_type';
import type { President__yearsInOffice__constructed_field } from '../../../President/fields/yearsInOffice/output_type';
import type { Query__Header__output_type } from '../../../Query/fields/Header/output_type';
import type { Query__featuredPresident__constructed_field } from '../../../Query/fields/featuredPresident/output_type';

export type Query__MountRushmorePage__param = {
  readonly data: {
    readonly Header: Query__Header__output_type;
    readonly featuredPresident: ReturnType<
      typeof Query__featuredPresident__constructed_field.readerSelectionSet<
        unknown,
        {
          readonly othersOnMountRushmore: ReturnType<
            typeof President__othersOnMountRushmore__constructed_field.readerSelectionSet<
              unknown,
              {
                readonly name: ReturnType<
                  typeof President__name__constructed_field.noSelectionSet
                >;
                readonly predecessor: ReturnType<
                  typeof President__predecessor__constructed_field.readerSelectionSet<
                    unknown,
                    {
                      readonly name: ReturnType<
                        typeof President__name__constructed_field.noSelectionSet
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
        }
      >
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof Query__entity;
};
