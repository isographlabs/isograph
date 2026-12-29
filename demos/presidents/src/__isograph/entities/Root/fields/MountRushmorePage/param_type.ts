import type { ReadonlyCell } from '@isograph/runtime';
import type { Root__silly__read } from '../../../../entities/Root/fields/silly/output_type';
import type { Root__term__read } from '../../../../entities/Root/fields/term/output_type';
import type { String__uppercase__read } from '../../../../entities/String/fields/uppercase/output_type';
import type { Term__Card__output_type } from '../../../../entities/Term/fields/Card/output_type';
import type { every_type__log__read } from '../../../../every_type/fields/log/output_type';

type Type0__Term = {
  readonly Some: {
    /** Selecting the portrait opens that president’s gallery. */
    readonly Card: Term__Card__output_type;
  } | null;
};
export type Root__MountRushmorePage__param = {
  readonly data: ReadonlyCell<{
    /** The demo ends with Nixon (37). Looking up 38 returns None. */
    readonly jefferson: ReturnType<typeof Root__term__read<Type0__Term>>;
    /** The demo ends with Nixon (37). Looking up 38 returns None. */
    readonly lincoln: ReturnType<typeof Root__term__read<Type0__Term>>;
    readonly log: ReturnType<typeof every_type__log__read<null, string>>;
    /** The demo ends with Nixon (37). Looking up 38 returns None. */
    readonly roosevelt: ReturnType<typeof Root__term__read<Type0__Term>>;
    readonly silly: ReturnType<
      typeof Root__silly__read<{
        /** The conversion ignores the browser’s language setting. */
        readonly uppercase: ReturnType<typeof String__uppercase__read<string>>;
      }>
    >;
    /** The demo ends with Nixon (37). Looking up 38 returns None. */
    readonly washington: ReturnType<typeof Root__term__read<Type0__Term>>;
  }>;
  readonly parameters: {};
  readonly self: null;
};
