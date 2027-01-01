import type { ReadonlyCell } from '@isograph/runtime';
import type { Pet__PetCard__output_type } from '../../../../entities/Pet/fields/PetCard/output_type';
import type { PetEdge__node__read } from '../../../../entities/PetEdge/fields/node/output_type';
import type { PetEdge } from '../../../../types';

export type PetEdge__PetOfEdge__param = {
  readonly data: ReadonlyCell<{
    readonly node: ReturnType<
      typeof PetEdge__node__read<{
        readonly PetCard: Pet__PetCard__output_type;
      }>
    >;
  }>;
  readonly parameters: {};
  readonly self: PetEdge;
};
