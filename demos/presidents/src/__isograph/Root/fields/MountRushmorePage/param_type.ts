import type { Root__term__read } from '../../../Root/fields/term/output_type';
import type { Term__Card__output_type } from '../../../Term/fields/Card/output_type';
import type { Root } from '../../../types';

type Type0__Term = {
  readonly Some: {
    readonly Card: Term__Card__output_type;
  } | null;
};
export type Root__MountRushmorePage__param = {
  readonly data: {
    readonly jefferson: ReturnType<typeof Root__term__read<Type0__Term>>;
    readonly lincoln: ReturnType<typeof Root__term__read<Type0__Term>>;
    readonly roosevelt: ReturnType<typeof Root__term__read<Type0__Term>>;
    readonly washington: ReturnType<typeof Root__term__read<Type0__Term>>;
  };
  readonly parameters: readonly [];
  readonly self: Root;
};
