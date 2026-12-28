import type { ReadonlyCell } from '@isograph/runtime';
import type { President__tabTitle__output_type } from '../../../../entities/President/fields/tabTitle/output_type';
import type { PresidentRef__fetch__read } from '../../../../entities/PresidentRef/fields/fetch/output_type';
import type { Root__term__read } from '../../../../entities/Root/fields/term/output_type';
import type { Term__Lineage__output_type } from '../../../../entities/Term/fields/Lineage/output_type';
import type { Root__LineagePage__parameters } from './parameters_type';

export type Root__LineagePage__param = {
  readonly data: ReadonlyCell<{
    readonly term: ReturnType<
      typeof Root__term__read<{
        readonly Some: {
          readonly Lineage: Term__Lineage__output_type;
          readonly president: {
            readonly fetch: ReturnType<
              typeof PresidentRef__fetch__read<{
                readonly tabTitle: President__tabTitle__output_type;
              }>
            >;
          };
        } | null;
      }>
    >;
  }>;
  readonly parameters: Root__LineagePage__parameters;
  readonly self: null;
};
