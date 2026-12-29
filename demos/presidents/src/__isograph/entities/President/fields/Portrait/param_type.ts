import type { ReadonlyCell } from '@isograph/runtime';
import type { President__isFavorite__output_type } from '../../../../entities/President/fields/isFavorite/output_type';
import type { Name, PresidentId } from '../../../../types';

export type President__Portrait__param = {
  readonly data: ReadonlyCell<{
    /** Both terms of the same president share one favorite. */
    readonly isFavorite: President__isFavorite__output_type;
    /** The gallery and browser tab use the same name. */
    readonly name: Name;
    readonly portrait: {
      /** A full phrase, such as Painted by Gilbert Stuart in 1803. */
      readonly credit: string;
      /** The URL points to the WebP portrait bundled with the demo. */
      readonly url: string;
    };
  }>;
  readonly parameters: {};
  readonly self: PresidentId;
};
