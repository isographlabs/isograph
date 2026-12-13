import type { User as User__entity } from '../../../../HomePage';
import type { User__bestFriendId__constructed_field } from '../../../User/fields/bestFriendId/output_type';

export type User__bestFriend__param = {
  readonly data: {
    readonly bestFriendId: ReturnType<
      typeof User__bestFriendId__constructed_field.noSelectionSet
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof User__entity;
};
