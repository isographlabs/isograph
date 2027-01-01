import type { ReadonlyCell } from '@isograph/runtime';
import type { President__BiographySection__output_type } from '../../../../entities/President/fields/BiographySection/output_type';
import type { President__RevealFunFact__output_type } from '../../../../entities/President/fields/RevealFunFact/output_type';
import type { President__ZoomablePortrait__output_type } from '../../../../entities/President/fields/ZoomablePortrait/output_type';
import type { President__tabTitle__output_type } from '../../../../entities/President/fields/tabTitle/output_type';
import type { Root__Stepper__output_type } from '../../../../entities/Root/fields/Stepper/output_type';
import type { Term__Card__output_type } from '../../../../entities/Term/fields/Card/output_type';
import type { Term__Nameplate__output_type } from '../../../../entities/Term/fields/Nameplate/output_type';
import type { Async, Option, Result } from '../../../../types';
import type { Root__GalleryPage__parameters } from './parameters_type';

type Type0__Term = ReadonlyCell<
  Async<
    Result<
      Option<{
        /** The demo returns None before Washington and after Nixon. */
        readonly neighbor: {
          /** Selecting the portrait opens that president’s gallery. */
          readonly Card: Term__Card__output_type;
        };
      }>
    >
  >
>;
export type Root__GalleryPage__param = {
  readonly data: {
    /** The left and right arrow keys do the same thing as Previous and Next. */
    readonly Stepper: Root__Stepper__output_type;
    readonly hero: ReadonlyCell<
      Async<
        Result<
          Option<{
            /** The demo ends with Nixon (37). Looking up 38 returns None. */
            readonly term: {
              /** The caption shows who held office, when and how the term ended. */
              readonly Nameplate: Term__Nameplate__output_type;
              /** Cleveland held office as the 22nd and 24th president. */
              readonly president: {
                /** Only an ID sends a request. A record is there at once. */
                readonly fetch: {
                  /** The section shows the panel as soon as its code is there. */
                  readonly BiographySection:
                    President__BiographySection__output_type;
                  /** Both requests start at the click. */
                  readonly RevealFunFact: President__RevealFunFact__output_type;
                  /** The controls magnify the portrait without enlarging its frame. */
                  readonly ZoomablePortrait:
                    President__ZoomablePortrait__output_type;
                  /** Leaving the page restores the original browser tab title. */
                  readonly tabTitle: President__tabTitle__output_type;
                };
              };
            };
          }>
        >
      >
    >;
    readonly predecessor: Type0__Term;
    readonly successor: Type0__Term;
  };
  readonly parameters: Root__GalleryPage__parameters;
  readonly self: null;
};
