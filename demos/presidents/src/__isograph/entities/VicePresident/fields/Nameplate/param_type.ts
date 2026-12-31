import type { ReadonlyCell } from '@isograph/runtime';
import type { VicePresident__name__output_type } from '../../../../entities/VicePresident/fields/name/output_type';
import type { VicePresident__nickname__output_type } from '../../../../entities/VicePresident/fields/nickname/output_type';

export type VicePresident__Nameplate__param = {
  readonly data: ReadonlyCell<{
    readonly name: VicePresident__name__output_type;
    readonly nickname: VicePresident__nickname__output_type;
  }>;
  readonly parameters: {};
  readonly self: string;
};
