import type { Presidency as Presidency__entity } from '../../../../data-layer/entities';
import type { Presidency__president__constructed_field } from '../../../Presidency/fields/president/output_type';
import type { President__Card__output_type } from '../../../President/fields/Card/output_type';
import type { President__Nameplate__output_type } from '../../../President/fields/Nameplate/output_type';
import type { President__Portrait__output_type } from '../../../President/fields/Portrait/output_type';
import type { President__Stepper__output_type } from '../../../President/fields/Stepper/output_type';
import type { President__TabTitle__output_type } from '../../../President/fields/TabTitle/output_type';
import type { President__number__constructed_field } from '../../../President/fields/number/output_type';
import type { President__predecessor__constructed_field } from '../../../President/fields/predecessor/output_type';
import type { President__successor__constructed_field } from '../../../President/fields/successor/output_type';

export type Presidency__GalleryPage__param = {
  readonly data: {
    readonly president: ReturnType<
      typeof Presidency__president__constructed_field.readerSelectionSet<
        unknown,
        {
          readonly Nameplate: President__Nameplate__output_type;
          readonly Portrait: President__Portrait__output_type;
          readonly Stepper: President__Stepper__output_type;
          readonly TabTitle: President__TabTitle__output_type;
          readonly number: ReturnType<
            typeof President__number__constructed_field.noSelectionSet
          >;
          readonly predecessor: ReturnType<
            typeof President__predecessor__constructed_field.readerSelectionSet<
              unknown,
              {
                readonly Card: President__Card__output_type;
              }
            >
          >;
          readonly successor: ReturnType<
            typeof President__successor__constructed_field.readerSelectionSet<
              unknown,
              {
                readonly Card: President__Card__output_type;
              }
            >
          >;
        }
      >
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof Presidency__entity;
};
