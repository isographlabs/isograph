import type { Root as Root__entity } from '../../../../data-layer/entities';
import type { President__Nameplate__output_type } from '../../../President/fields/Nameplate/output_type';
import type { Root__presidents__constructed_field } from '../../../Root/fields/presidents/output_type';
import type { Root__presidentsLink__constructed_field } from '../../../Root/fields/presidentsLink/output_type';

export type Root__PresidentsPage__param = {
  readonly data: {
    readonly presidents: ReturnType<
      typeof Root__presidents__constructed_field.readerSelectionSet<unknown, {
        readonly Nameplate: President__Nameplate__output_type;
      }>
    >;
    readonly presidentsLink: ReturnType<
      typeof Root__presidentsLink__constructed_field.readerSelectionSet<
        unknown,
        {
          readonly Nameplate: President__Nameplate__output_type;
        }
      >
    >;
  };
  readonly parameters: readonly [];
  readonly self: typeof Root__entity;
};
