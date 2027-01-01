import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import type { Advertisement__message__output_type } from '../../../../entities/Advertisement/fields/message/output_type';
import type { BlogPost__title__output_type } from '../../../../entities/BlogPost/fields/title/output_type';
import type { CheckIn__location__output_type } from '../../../../entities/CheckIn/fields/location/output_type';
import type { NewsfeedEdge__node__read } from '../../../../entities/NewsfeedEdge/fields/node/output_type';
import type { NewsfeedItem__NewsfeedDetails__output_type } from '../../../../entities/NewsfeedItem/fields/NewsfeedDetails/output_type';
import type { NewsfeedEdge } from '../../../../types';

export type NewsfeedEdge__NewsfeedEntry__param = {
  readonly data: ReadonlyCell<{
    readonly node: ReturnType<
      typeof NewsfeedEdge__node__read<{
        readonly Advertisement: {
          readonly message: Advertisement__message__output_type;
        } | null;
        readonly BlogPost: {
          readonly title: BlogPost__title__output_type;
        } | null;
        readonly CheckIn: {
          readonly location: CheckIn__location__output_type;
        } | null;
        readonly loadDetails: () => ItemCleanupPair<
          NewsfeedItem__NewsfeedDetails__output_type
        >;
      }>
    >;
  }>;
  readonly parameters: {};
  readonly self: NewsfeedEdge;
};
