import type { Option__asSome$President__read } from '../../../Option/fields/asSome$President/output_type';
import type { President__Card__output_type } from '../../../President/fields/Card/output_type';
import type { President__Nameplate__output_type } from '../../../President/fields/Nameplate/output_type';
import type { President__Portrait__output_type } from '../../../President/fields/Portrait/output_type';
import type { President__TabTitle__output_type } from '../../../President/fields/TabTitle/output_type';
import type { Root__Stepper__output_type } from '../../../Root/fields/Stepper/output_type';
import type { Root__neighbor__read } from '../../../Root/fields/neighbor/output_type';
import type { Root__president__read } from '../../../Root/fields/president/output_type';
import type { Root } from '../../../types';
import type { Root__GalleryPage__parameters } from './parameters_type';

export type Root__GalleryPage__param = {
  readonly data: {
    readonly Stepper: Root__Stepper__output_type;
    readonly predecessor: ReturnType<
      typeof Root__neighbor__read<{
        readonly asSome: ReturnType<
          typeof Option__asSome$President__read<{
            readonly Card: President__Card__output_type;
          }>
        >;
      }>
    >;
    readonly president: ReturnType<
      typeof Root__president__read<{
        readonly asSome: ReturnType<
          typeof Option__asSome$President__read<{
            readonly Nameplate: President__Nameplate__output_type;
            readonly Portrait: President__Portrait__output_type;
            readonly TabTitle: President__TabTitle__output_type;
          }>
        >;
      }>
    >;
    readonly successor: ReturnType<
      typeof Root__neighbor__read<{
        readonly asSome: ReturnType<
          typeof Option__asSome$President__read<{
            readonly Card: President__Card__output_type;
          }>
        >;
      }>
    >;
  };
  readonly parameters: Root__GalleryPage__parameters;
  readonly self: Root;
};
