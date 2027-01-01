import type { ReadonlyCell } from '@isograph/runtime';
import type { Activity__ActivityEntry__output_type } from '../../../../entities/Activity/fields/ActivityEntry/output_type';
import type { CheckIn__location__output_type } from '../../../../entities/CheckIn/fields/location/output_type';
import type { CheckIn__time__output_type } from '../../../../entities/CheckIn/fields/time/output_type';
import type { Pet__PetCard__output_type } from '../../../../entities/Pet/fields/PetCard/output_type';
import type { Pet__activities__read } from '../../../../entities/Pet/fields/activities/output_type';
import type { Pet__checkIns__read } from '../../../../entities/Pet/fields/checkIns/output_type';
import type { Pet__favoritePhrase__output_type } from '../../../../entities/Pet/fields/favoritePhrase/output_type';
import type { Pet__nicknames__output_type } from '../../../../entities/Pet/fields/nicknames/output_type';
import type { Pet__potentialBestFriends__read } from '../../../../entities/Pet/fields/potentialBestFriends/output_type';
import type { Pet__stats__read } from '../../../../entities/Pet/fields/stats/output_type';
import type { Pet__vetVisits__read } from '../../../../entities/Pet/fields/vetVisits/output_type';
import type { PetStats__StatsList__output_type } from '../../../../entities/PetStats/fields/StatsList/output_type';
import type { VetVisit__reason__output_type } from '../../../../entities/VetVisit/fields/reason/output_type';

export type Pet__PetDetails__param = {
  readonly data: ReadonlyCell<{
    /** Check-ins and visits to the vet, newest first */
    readonly activities: ReturnType<
      typeof Pet__activities__read<{
        readonly ActivityEntry: Activity__ActivityEntry__output_type;
      }>
    >;
    /** Even pets use social media, mmkay. The newest check-in is first. */
    readonly checkIns: ReturnType<
      typeof Pet__checkIns__read<{
        readonly id: string;
        readonly location: CheckIn__location__output_type;
        readonly time: CheckIn__time__output_type;
      }>
    >;
    /** It's probably something from David Foster Wallace or Dostoevsky, keep up. */
    readonly favoritePhrase: Pet__favoritePhrase__output_type;
    /** What you call the pet when you're very happy */
    readonly nicknames: Pet__nicknames__output_type;
    /** Hold your enemies close... */
    readonly potentialBestFriends: ReturnType<
      typeof Pet__potentialBestFriends__read<{
        readonly PetCard: Pet__PetCard__output_type;
        readonly id: string;
      }>
    >;
    /** Charisma? 100%. The value is null if nobody has measured this pet. */
    readonly stats: ReturnType<
      typeof Pet__stats__read<{
        readonly Some: {
          readonly StatsList: PetStats__StatsList__output_type;
        } | null;
      }>
    >;
    /** The visits to the vet, newest first. The list is null if the pet has no clinic. */
    readonly vetVisits: ReturnType<
      typeof Pet__vetVisits__read<{
        readonly id: string;
        readonly reason: VetVisit__reason__output_type;
      }>
    >;
  }>;
  readonly parameters: {};
  readonly self: string;
};
