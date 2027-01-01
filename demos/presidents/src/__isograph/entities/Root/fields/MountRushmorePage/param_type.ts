import type { ReadonlyCell } from '@isograph/runtime';
import type { Root__silly__read } from '../../../../entities/Root/fields/silly/output_type';
import type { Root__sillyPet__read } from '../../../../entities/Root/fields/sillyPet/output_type';
import type { Root__term__read } from '../../../../entities/Root/fields/term/output_type';
import type {
  SillyPet__birthday__opaque,
  SillyPet__birthday__read,
} from '../../../../entities/SillyPet/fields/birthday/output_type';
import type { SillyPet__bring__output_type } from '../../../../entities/SillyPet/fields/bring/output_type';
import type { SillyPet__greeting__output_type } from '../../../../entities/SillyPet/fields/greeting/output_type';
import type { SillyPet__shout__output_type } from '../../../../entities/SillyPet/fields/shout/output_type';
import type { String__uppercase__read } from '../../../../entities/String/fields/uppercase/output_type';
import type { Term__Card__output_type } from '../../../../entities/Term/fields/Card/output_type';
import type { every_type__log__output_type } from '../../../../every_type/fields/log/output_type';
import type { Option, SillyName } from '../../../../types';

type Type0__Record = Record<PropertyKey, never>;
type Type1 = {
  readonly kind: 'Async.Pending';
  readonly value: Type0__Record;
};
type Type2__Term = {
  readonly kind: 'Async.Ready';
  readonly value: {
    readonly kind: 'Result.Err';
    readonly value: Type0__Record;
  } | {
    readonly kind: 'Result.Ok';
    readonly value: {
      readonly kind: 'Option.None';
      readonly value: Type0__Record;
    } | {
      readonly kind: 'Option.Some';
      readonly value: {
        /** Selecting the portrait opens that president’s gallery. */
        readonly Card: Term__Card__output_type;
      };
    };
  };
};
export type Root__MountRushmorePage__param = {
  readonly data: ReadonlyCell<{
    /** The demo ends with Nixon (37). Looking up 38 returns None. */
    readonly jefferson: ReturnType<
      typeof Root__term__read<Type1 | Type2__Term>
    >;
    /** The demo ends with Nixon (37). Looking up 38 returns None. */
    readonly lincoln: ReturnType<typeof Root__term__read<Type1 | Type2__Term>>;
    /** Prints `text` when it is constructed and at its cleanup. */
    readonly log: every_type__log__output_type<null>;
    /** The demo ends with Nixon (37). Looking up 38 returns None. */
    readonly roosevelt: ReturnType<
      typeof Root__term__read<Type1 | Type2__Term>
    >;
    readonly silly: ReturnType<
      typeof Root__silly__read<{
        /** The conversion ignores the browser’s language setting. */
        readonly uppercase: ReturnType<typeof String__uppercase__read<string>>;
      }>
    >;
    readonly sillyPet: ReturnType<
      typeof Root__sillyPet__read<{
        readonly birthday: ReturnType<
          typeof SillyPet__birthday__read<Option<SillyPet__birthday__opaque>>
        >;
        readonly bring: SillyPet__bring__output_type<string>;
        readonly greeting: SillyPet__greeting__output_type;
        /** How the pet feels. */
        readonly mood: {
          readonly Hungry: {
            /** What the pet wants. */
            readonly wants: string;
          } | null;
        };
        /** What the pet is called. */
        readonly name: SillyName;
        readonly shout: SillyPet__shout__output_type;
        /** What the pet hides. */
        readonly toys: {
          /** One of them. */
          readonly first: string;
          /** The other one. */
          readonly second: string;
        };
      }>
    >;
    /** The demo ends with Nixon (37). Looking up 38 returns None. */
    readonly washington: ReturnType<
      typeof Root__term__read<Type1 | Type2__Term>
    >;
  }>;
  readonly parameters: {};
  readonly self: null;
};
