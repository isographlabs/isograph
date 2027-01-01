import type { ReadonlyCell } from '@isograph/runtime';
import type { Advertisement__advertiser__output_type } from '../../../../entities/Advertisement/fields/advertiser/output_type';
import type { BlogPost__content__output_type } from '../../../../entities/BlogPost/fields/content/output_type';
import type { CheckIn__time__output_type } from '../../../../entities/CheckIn/fields/time/output_type';
import type { NewsfeedItem } from '../../../../types';

export type NewsfeedItem__NewsfeedDetails__param = {
  readonly data: ReadonlyCell<{
    readonly Advertisement: {
      readonly advertiser: Advertisement__advertiser__output_type;
    } | null;
    readonly BlogPost: {
      readonly content: BlogPost__content__output_type;
    } | null;
    readonly CheckIn: {
      readonly time: CheckIn__time__output_type;
    } | null;
  }>;
  readonly parameters: {};
  readonly self: NewsfeedItem;
};
