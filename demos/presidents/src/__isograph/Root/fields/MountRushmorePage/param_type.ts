import type { Option__asSome$President__read } from '../../../Option/fields/asSome$President/output_type';
import type { President__Card__output_type } from '../../../President/fields/Card/output_type';
import type { Root__president__read } from '../../../Root/fields/president/output_type';
import type { Root } from '../../../types';

type Type0__President = {
  readonly asSome: ReturnType<
    typeof Option__asSome$President__read<{
      readonly Card: President__Card__output_type;
    }>
  >;
};
export type Root__MountRushmorePage__param = {
  readonly data: {
    readonly jefferson: ReturnType<
      typeof Root__president__read<Type0__President>
    >;
    readonly lincoln: ReturnType<
      typeof Root__president__read<Type0__President>
    >;
    readonly roosevelt: ReturnType<
      typeof Root__president__read<Type0__President>
    >;
    readonly washington: ReturnType<
      typeof Root__president__read<Type0__President>
    >;
  };
  readonly parameters: readonly [];
  readonly self: Root;
};
