import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { President__Card__output_type } from '../../../President/fields/Card/output_type';
import type { President__facts__output_type } from '../../../President/fields/facts/output_type';
import type { President } from '../../../types';

export type President__TimelineRow__param = {
  readonly data: {
    readonly Card: President__Card__output_type;
    readonly facts: President__facts__output_type;
    readonly loadFacts: () => ItemCleanupPair<President__facts__output_type>;
  };
  readonly parameters: readonly [];
  readonly self: President;
};
