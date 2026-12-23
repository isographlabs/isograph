import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { President__TabTitle__output_type } from '../../../President/fields/TabTitle/output_type';
import type { President__ZoomablePortrait__output_type } from '../../../President/fields/ZoomablePortrait/output_type';
import type { President__funFact__output_type } from '../../../President/fields/funFact/output_type';
import type { Root__Stepper__output_type } from '../../../Root/fields/Stepper/output_type';
import type { Root__neighbor__read } from '../../../Root/fields/neighbor/output_type';
import type { Root__term__read } from '../../../Root/fields/term/output_type';
import type { Term__Card__output_type } from '../../../Term/fields/Card/output_type';
import type { Term__Nameplate__output_type } from '../../../Term/fields/Nameplate/output_type';
import type { Term__president__read } from '../../../Term/fields/president/output_type';
import type { Root__GalleryPage__parameters } from './parameters_type';

type Type0__Term = {
  readonly Some: {
    readonly Card: Term__Card__output_type;
  } | null;
};
export type Root__GalleryPage__param = {
  readonly data: {
    readonly Stepper: Root__Stepper__output_type;
    readonly predecessor: ReturnType<typeof Root__neighbor__read<Type0__Term>>;
    readonly successor: ReturnType<typeof Root__neighbor__read<Type0__Term>>;
    readonly term: ReturnType<
      typeof Root__term__read<{
        readonly Some: {
          readonly Nameplate: Term__Nameplate__output_type;
          readonly president: ReturnType<
            typeof Term__president__read<{
              readonly TabTitle: President__TabTitle__output_type;
              readonly ZoomablePortrait:
                President__ZoomablePortrait__output_type;
              readonly funFact: () => ItemCleanupPair<
                President__funFact__output_type
              >;
            }>
          >;
        } | null;
      }>
    >;
  };
  readonly parameters: Root__GalleryPage__parameters;
  readonly self: null;
};
