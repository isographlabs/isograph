import type { ReadonlyCell } from '@isograph/runtime';
import type { Root__firstVicePresident__read } from '../../../../entities/Root/fields/firstVicePresident/output_type';
import type { Root__vicePresident__read } from '../../../../entities/Root/fields/vicePresident/output_type';
import type { Root__vicePresidentCount__output_type } from '../../../../entities/Root/fields/vicePresidentCount/output_type';
import type { Root__vicePresidents__read } from '../../../../entities/Root/fields/vicePresidents/output_type';
import type { VicePresident__Nameplate__output_type } from '../../../../entities/VicePresident/fields/Nameplate/output_type';
import type { VicePresident__RevealHomeState__output_type } from '../../../../entities/VicePresident/fields/RevealHomeState/output_type';
import type { Root__VicePresidentsPage__parameters } from './parameters_type';

export type Root__VicePresidentsPage__param = {
  readonly data: ReadonlyCell<{
    readonly firstVicePresident: ReturnType<
      typeof Root__firstVicePresident__read<{
        readonly Nameplate: VicePresident__Nameplate__output_type;
      }>
    >;
    readonly vicePresident: ReturnType<
      typeof Root__vicePresident__read<{
        readonly Some: {
          readonly Nameplate: VicePresident__Nameplate__output_type;
          /** The request for the home state starts at the click. */
          readonly RevealHomeState: VicePresident__RevealHomeState__output_type;
        } | null;
      }>
    >;
    readonly vicePresidentCount: Root__vicePresidentCount__output_type;
    readonly vicePresidents: ReturnType<
      typeof Root__vicePresidents__read<{
        readonly Nameplate: VicePresident__Nameplate__output_type;
        readonly id: string;
      }>
    >;
  }>;
  readonly parameters: Root__VicePresidentsPage__parameters;
  readonly self: null;
};
