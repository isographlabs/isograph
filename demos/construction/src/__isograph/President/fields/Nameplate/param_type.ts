import type { President as President__entity } from '../../../../data-layer/entities';
import type { Name__asString__constructed_field } from '../../../Name/fields/asString/output_type';
import type { President__name__constructed_field } from '../../../President/fields/name/output_type';
import type { President__number__constructed_field } from '../../../President/fields/number/output_type';
import type { President__portraitCredit__constructed_field } from '../../../President/fields/portraitCredit/output_type';
import type { President__yearsInOffice__constructed_field } from '../../../President/fields/yearsInOffice/output_type';
import type { String__uppercase__constructed_field } from '../../../String/fields/uppercase/output_type';

export type President__Nameplate__param = {
  readonly data: {
    readonly name: ReturnType<
      typeof President__name__constructed_field.readerSelectionSet<unknown, {
        readonly asString: ReturnType<
          typeof Name__asString__constructed_field.readerSelectionSet<unknown, {
            readonly uppercase: ReturnType<
              typeof String__uppercase__constructed_field.noSelectionSet
            >;
          }>
        >;
      }>
    >;
    readonly number: ReturnType<
      typeof President__number__constructed_field.noSelectionSet
    >;
    readonly portraitCredit: ReturnType<
      typeof President__portraitCredit__constructed_field.noSelectionSet
    >;
    readonly yearsInOffice: ReturnType<
      typeof President__yearsInOffice__constructed_field.noSelectionSet
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof President__entity;
};
