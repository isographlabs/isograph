import type { nominal } from '@isograph/runtime';
import type { DateTime as DateTime__entity } from '../DateTime.ts';
import type { GraphQLFetch as GraphQLFetch__entity } from './plugins/graphql/fetch';
import type {
  DataId as Address__entity,
  DataId as BestFriendRelationship__entity,
  DataId as CheckInPayload__entity,
  GraphQLStore as GraphQLStore__entity,
  DataId as InsuranceQuote__entity,
  DataId as Mutation__entity,
  DataId as NewsfeedConnection__entity,
  DataId as NewsfeedEdge__entity,
  DataId as PageInfo__entity,
  DataId as PetConnection__entity,
  DataId as PetEdge__entity,
  DataId as PetStats__entity,
  DataId as Query__entity,
  DataId as SetBestFriendPayload__entity,
  DataId as SetTaglinePayload__entity,
} from './plugins/graphql/store';

export type Activity = {
  readonly kind: 'Activity.CheckIn';
  readonly value: CheckIn;
} | {
  readonly kind: 'Activity.VetVisit';
  readonly value: VetVisit;
};
export type Address = Address__entity;
export type Advertisement = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Advertisement'];
};
export type BestFriendRelationship = BestFriendRelationship__entity;
export type BlogPost = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['BlogPost'];
};
export type CheckIn = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['CheckIn'];
};
export type CheckInInput = {
  readonly location: string;
  readonly petId: string;
} & {
  readonly [nominal]: readonly ['CheckInInput'];
};
export type CheckInPayload = CheckInPayload__entity;
export type Clinic = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Clinic'];
};
export type Comment = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Comment'];
};
export type DateTime = typeof DateTime__entity;
export type GraphQLFetch = GraphQLFetch__entity;
export type GraphQLStore = GraphQLStore__entity;
export type InsuranceQuote = InsuranceQuote__entity;
export type Mutation = Mutation__entity;
export type Never = {
  readonly kind: 'Never';
  readonly value: never;
};
export type NewsfeedConnection = NewsfeedConnection__entity;
export type NewsfeedEdge = NewsfeedEdge__entity;
export type NewsfeedItem = {
  readonly kind: 'NewsfeedItem.Advertisement';
  readonly value: Advertisement;
} | {
  readonly kind: 'NewsfeedItem.BlogPost';
  readonly value: BlogPost;
} | {
  readonly kind: 'NewsfeedItem.CheckIn';
  readonly value: CheckIn;
};
export type Node = {
  readonly kind: 'Node.Advertisement';
  readonly value: Advertisement;
} | {
  readonly kind: 'Node.BlogPost';
  readonly value: BlogPost;
} | {
  readonly kind: 'Node.CheckIn';
  readonly value: CheckIn;
} | {
  readonly kind: 'Node.Clinic';
  readonly value: Clinic;
} | {
  readonly kind: 'Node.Comment';
  readonly value: Comment;
} | {
  readonly kind: 'Node.Person';
  readonly value: Person;
} | {
  readonly kind: 'Node.Pet';
  readonly value: Pet;
} | {
  readonly kind: 'Node.VetVisit';
  readonly value: VetVisit;
};
export type Option<T> =
  & ({
    readonly kind: 'Option.None';
    readonly value: null;
  } | {
    readonly kind: 'Option.Some';
    readonly value: T;
  })
  & {
    readonly [nominal]: readonly ['Option', (value: T) => T];
  };
export type PageInfo = PageInfo__entity;
export type Person = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Person'];
};
export type Pet = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['Pet'];
};
export type PetConnection = PetConnection__entity;
export type PetEdge = PetEdge__entity;
export type PetFilter = {
  readonly hasBestFriend: Option<boolean>;
  readonly minimumAge: number;
  readonly species: Option<ReadonlyArray<Species>>;
} & {
  readonly [nominal]: readonly ['PetFilter'];
};
export type PetOrder = {
  readonly kind: 'PetOrder.AGE';
  readonly value: null;
} | {
  readonly kind: 'PetOrder.NAME';
  readonly value: null;
};
export type PetStats = PetStats__entity;
export type Query = Query__entity;
export type Result<$T, E> =
  & ({
    readonly kind: 'Result.Err';
    readonly value: E;
  } | {
    readonly kind: 'Result.Ok';
    readonly value: $T;
  })
  & {
    readonly [nominal]: readonly ['Result', (value: $T) => $T, (value: E) => E];
  };
export type SearchResult = {
  readonly kind: 'SearchResult.Clinic';
  readonly value: Clinic;
} | {
  readonly kind: 'SearchResult.Pet';
  readonly value: Pet;
};
export type SetBestFriendPayload = SetBestFriendPayload__entity;
export type SetTaglineInput = {
  readonly petId: string;
  readonly tagline: string;
} & {
  readonly [nominal]: readonly ['SetTaglineInput'];
};
export type SetTaglinePayload = SetTaglinePayload__entity;
export type SourcePosition = {
  readonly column: number;
  readonly line: number;
} & {
  readonly [nominal]: readonly ['SourcePosition'];
};
export type Species = {
  readonly kind: 'Species.CAT';
  readonly value: null;
} | {
  readonly kind: 'Species.DOG';
  readonly value: null;
};
export type VetVisit = {
  readonly id: string;
} & {
  readonly [nominal]: readonly ['VetVisit'];
};
