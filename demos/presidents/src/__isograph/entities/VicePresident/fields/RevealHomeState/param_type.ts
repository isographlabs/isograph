import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import type { VicePresident__homeState__output_type } from '../../../../entities/VicePresident/fields/homeState/output_type';
import type { VicePresident__name__output_type } from '../../../../entities/VicePresident/fields/name/output_type';

export type VicePresident__RevealHomeState__param = {
  readonly data: ReadonlyCell<{
    readonly loadHomeState: () => ItemCleanupPair<{
      readonly homeState: VicePresident__homeState__output_type;
      readonly name: VicePresident__name__output_type;
    }>;
    readonly name: VicePresident__name__output_type;
  }>;
  readonly parameters: {};
  readonly self: string;
};
