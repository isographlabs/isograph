import type { ReadonlyCell } from '@isograph/runtime';
import type { President__RevealFunFact__output_type } from '../../../../entities/President/fields/RevealFunFact/output_type';
import type { President__ZoomablePortrait__output_type } from '../../../../entities/President/fields/ZoomablePortrait/output_type';
import type { President__tabTitle__output_type } from '../../../../entities/President/fields/tabTitle/output_type';
import type { PresidentRef__fetch__read } from '../../../../entities/PresidentRef/fields/fetch/output_type';
import type { Root__Stepper__output_type } from '../../../../entities/Root/fields/Stepper/output_type';
import type { Root__neighbor__read } from '../../../../entities/Root/fields/neighbor/output_type';
import type { Root__term__read } from '../../../../entities/Root/fields/term/output_type';
import type { Term__Card__output_type } from '../../../../entities/Term/fields/Card/output_type';
import type { Term__Nameplate__output_type } from '../../../../entities/Term/fields/Nameplate/output_type';
import type { Root__GalleryPage__parameters } from './parameters_type';

type Type0__Term = {
  readonly Some: {
    readonly Card: Term__Card__output_type;
  } | null;
};
export type Root__GalleryPage__param = {
  readonly data: ReadonlyCell<{
    readonly Stepper: Root__Stepper__output_type;
    readonly predecessor: ReturnType<typeof Root__neighbor__read<Type0__Term>>;
    readonly successor: ReturnType<typeof Root__neighbor__read<Type0__Term>>;
    readonly term: ReturnType<
      typeof Root__term__read<{
        readonly Some: {
          readonly Nameplate: Term__Nameplate__output_type;
          readonly president: {
            readonly fetch: ReturnType<
              typeof PresidentRef__fetch__read<{
                readonly RevealFunFact: President__RevealFunFact__output_type;
                readonly ZoomablePortrait:
                  President__ZoomablePortrait__output_type;
                readonly tabTitle: President__tabTitle__output_type;
              }>
            >;
          };
        } | null;
      }>
    >;
  }>;
  readonly parameters: Root__GalleryPage__parameters;
  readonly self: null;
};
