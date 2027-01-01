import type { ReadonlyCell } from '@isograph/runtime';
import type { NewsfeedConnection__edges__read } from '../../../../entities/NewsfeedConnection/fields/edges/output_type';
import type { NewsfeedEdge__NewsfeedEntry__output_type } from '../../../../entities/NewsfeedEdge/fields/NewsfeedEntry/output_type';
import type { Person__pets__read } from '../../../../entities/Person/fields/pets/output_type';
import type { Pet__PetCard__output_type } from '../../../../entities/Pet/fields/PetCard/output_type';
import type { PetConnection__edges__read } from '../../../../entities/PetConnection/fields/edges/output_type';
import type { PetEdge__PetOfEdge__output_type } from '../../../../entities/PetEdge/fields/PetOfEdge/output_type';
import type { Root__favoritePet__read } from '../../../../entities/Root/fields/favoritePet/output_type';
import type { Root__newsfeed__read } from '../../../../entities/Root/fields/newsfeed/output_type';
import type { Root__pets__read } from '../../../../entities/Root/fields/pets/output_type';
import type { Root__viewer__read } from '../../../../entities/Root/fields/viewer/output_type';

export type Root__HomePage__param = {
  readonly data: ReadonlyCell<{
    readonly favoritePet: ReturnType<
      typeof Root__favoritePet__read<{
        readonly PetCard: Pet__PetCard__output_type;
      }>
    >;
    /** What happened lately, newest first, with some advertisements */
    readonly newsfeed: ReturnType<
      typeof Root__newsfeed__read<{
        readonly edges: ReturnType<
          typeof NewsfeedConnection__edges__read<{
            readonly NewsfeedEntry: NewsfeedEdge__NewsfeedEntry__output_type;
          }>
        >;
      }>
    >;
    /** All the pets! What more could you ask for? */
    readonly pets: ReturnType<
      typeof Root__pets__read<{
        readonly edges: ReturnType<
          typeof PetConnection__edges__read<{
            readonly PetOfEdge: PetEdge__PetOfEdge__output_type;
          }>
        >;
      }>
    >;
    /** The person who uses the app */
    readonly viewer: ReturnType<
      typeof Root__viewer__read<{
        /** The other direction of `Pet.owners` */
        readonly pets: ReturnType<
          typeof Person__pets__read<{
            readonly PetCard: Pet__PetCard__output_type;
            readonly id: string;
          }>
        >;
      }>
    >;
  }>;
  readonly parameters: {};
  readonly self: null;
};
