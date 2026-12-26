import { readFileSync } from 'node:fs';
import { GraphQLError, type GraphQLSchema } from 'graphql';
import { createSchema } from 'graphql-yoga';
import {
  createData,
  viewerId,
  type Advertisement,
  type BestFriendRelationship,
  type BlogPost,
  type CheckIn,
  type Clinic,
  type Comment,
  type Person,
  type Pet,
  type Species,
  type VetVisit,
} from './data.ts';
import { paginate, slice, type PageArguments } from './paginate.ts';

type NodeRecord =
  | Advertisement
  | BlogPost
  | CheckIn
  | Clinic
  | Comment
  | Person
  | Pet
  | VetVisit;

type PetFilter = {
  readonly species?: ReadonlyArray<Species> | null;
  readonly minimumAge: number;
  readonly hasBestFriend?: boolean | null;
};

type PetsArguments = PageArguments & {
  readonly filter?: PetFilter | null;
  readonly orderBy: 'NAME' | 'AGE';
};

const typeDefs = readFileSync(
  new URL('../schema.graphql', import.meta.url),
  'utf8',
);

/** Each schema has its own copy of the data, which its mutations change. */
export function createPetsSchema(): GraphQLSchema {
  const data = createData();

  const getPet = (id: string): Pet => {
    const pet = data.pets.get(id);
    if (pet == null) {
      throw new GraphQLError(`There is no pet with the ID "${id}".`);
    }
    return pet;
  };
  const updatePet = (pet: Pet) => {
    data.pets.set(pet.id, pet);
    return { pet };
  };
  const checkInsOf = (pet: Pet) =>
    newestFirst(
      [...data.checkIns.values()].filter(({ petId }) => petId === pet.id),
    );
  const vetVisitsOf = (pet: Pet) =>
    newestFirst(
      [...data.vetVisits.values()].filter(({ petId }) => petId === pet.id),
    );

  return createSchema({
    typeDefs,
    resolvers: {
      Query: {
        node: (_: unknown, { id }: { readonly id: string }) =>
          Object.values(data)
            .map((records: ReadonlyMap<string, NodeRecord>) => records.get(id))
            .find((record) => record != null),
        viewer: () => data.people.get(viewerId),
        pets: (_: unknown, { filter, orderBy, ...page }: PetsArguments) => {
          const pets = [...data.pets.values()]
            .filter((pet) => filter == null || matches(pet, filter))
            .sort((a, b) =>
              orderBy === 'AGE' ? a.age - b.age : compare(a.name, b.name),
            );
          return { ...paginate(pets, page), totalCount: pets.length };
        },
        pet: (_: unknown, { id }: { readonly id: string }) => data.pets.get(id),
        petByName: (_: unknown, { name }: { readonly name: string }) =>
          [...data.pets.values()].find(
            (pet) => pet.name.toLowerCase() === name.toLowerCase(),
          ),
        petsById: (
          _: unknown,
          { ids }: { readonly ids: ReadonlyArray<string> },
        ) => ids.map((id) => data.pets.get(id)),
        search: (
          _: unknown,
          {
            text,
            limit,
          }: { readonly text: string; readonly limit?: number | null },
        ) =>
          slice(
            [
              ...data.pets.values(),
              ...data.people.values(),
              ...data.clinics.values(),
            ].filter(({ name }) =>
              name.toLowerCase().includes(text.toLowerCase()),
            ),
            0,
            limit,
          ),
        newsfeed: (_: unknown, page: PageArguments) => {
          const advertisements = [...data.advertisements.values()];
          const items = newestFirst([
            ...data.checkIns.values(),
            ...data.posts.values(),
          ]).flatMap((item, index) => {
            const advertisement =
              index % 4 === 3 ? advertisements[(index - 3) / 4] : undefined;
            return advertisement == null ? [item] : [item, advertisement];
          });
          return paginate(items, page);
        },
      },
      Mutation: {
        setBestFriend: (
          _: unknown,
          {
            petId,
            bestFriendId,
          }: { readonly petId: string; readonly bestFriendId?: string | null },
        ) => {
          const pet = getPet(petId);
          if (bestFriendId == null) {
            return updatePet({ ...pet, bestFriendRelationship: null });
          }
          if (bestFriendId === petId) {
            throw new GraphQLError('A pet cannot be its own best friend.');
          }
          return updatePet({
            ...pet,
            bestFriendRelationship: {
              bestFriendId: getPet(bestFriendId).id,
              since: new Date().toISOString(),
            },
          });
        },
        setTagline: (
          _: unknown,
          {
            input: { petId, tagline },
          }: {
            readonly input: {
              readonly petId: string;
              readonly tagline: string;
            };
          },
        ) => updatePet({ ...getPet(petId), tagline }),
        checkIn: (
          _: unknown,
          {
            input: { petId, location },
          }: {
            readonly input: {
              readonly petId: string;
              readonly location: string;
            };
          },
        ) => {
          const checkIn: CheckIn = {
            kind: 'CheckIn',
            id: `check-in-${data.checkIns.size + 1}`,
            petId: getPet(petId).id,
            time: new Date().toISOString(),
            location,
          };
          data.checkIns.set(checkIn.id, checkIn);
          return { checkIn };
        },
      },
      Node: { __resolveType: ({ kind }: NodeRecord) => kind },
      Activity: { __resolveType: ({ kind }: CheckIn | VetVisit) => kind },
      SearchResult: {
        __resolveType: ({ kind }: Pet | Person | Clinic) => kind,
      },
      NewsfeedItem: {
        __resolveType: ({ kind }: CheckIn | BlogPost | Advertisement) => kind,
      },
      Pet: {
        nickname: (pet: Pet) => pet.nicknames[0],
        owners: (pet: Pet) => pet.ownerIds.map((id) => data.people.get(id)),
        potentialBestFriends: (pet: Pet) =>
          [...data.pets.values()].filter(
            ({ id }) =>
              id !== pet.id && id !== pet.bestFriendRelationship?.bestFriendId,
          ),
        checkIns: (
          pet: Pet,
          {
            limit,
            skip,
          }: { readonly limit?: number | null; readonly skip: number },
        ) => slice(checkInsOf(pet), skip, limit),
        clinic: (pet: Pet) =>
          pet.clinicId == null ? null : data.clinics.get(pet.clinicId),
        vetVisits: (pet: Pet) =>
          pet.clinicId == null ? null : vetVisitsOf(pet),
        activities: (pet: Pet) =>
          newestFirst([...checkInsOf(pet), ...vetVisitsOf(pet)]),
        insuranceQuote: (pet: Pet) => {
          if (pet.age > 15) {
            throw new GraphQLError(`${pet.name} is too old for an insurance.`);
          }
          return {
            insurer: 'Nine Lives Insurance',
            pricePerMonth: 9.5 + pet.age,
          };
        },
      },
      BestFriendRelationship: {
        bestFriend: ({ bestFriendId }: BestFriendRelationship) =>
          data.pets.get(bestFriendId),
      },
      Person: {
        pets: (person: Person) =>
          [...data.pets.values()].filter(({ ownerIds }) =>
            ownerIds.includes(person.id),
          ),
        posts: (person: Person) =>
          newestFirst(
            [...data.posts.values()].filter(
              ({ authorId }) => authorId === person.id,
            ),
          ),
      },
      Clinic: {
        patients: (clinic: Clinic) =>
          [...data.pets.values()].filter(
            ({ clinicId }) => clinicId === clinic.id,
          ),
      },
      CheckIn: { pet: ({ petId }: CheckIn) => data.pets.get(petId) },
      VetVisit: {
        pet: ({ petId }: VetVisit) => data.pets.get(petId),
        clinic: ({ clinicId }: VetVisit) => data.clinics.get(clinicId),
      },
      BlogPost: {
        author: ({ authorId }: BlogPost) => data.people.get(authorId),
        pets: ({ petIds }: BlogPost) => petIds.map((id) => data.pets.get(id)),
        comments: (post: BlogPost) =>
          [...data.comments.values()].filter(
            ({ postId }) => postId === post.id,
          ),
      },
      Comment: {
        author: ({ authorId }: Comment) => data.people.get(authorId),
        post: ({ postId }: Comment) => data.posts.get(postId),
      },
    },
  });
}

function matches(pet: Pet, filter: PetFilter): boolean {
  return (
    (filter.species == null || filter.species.includes(pet.species)) &&
    pet.age >= filter.minimumAge &&
    (filter.hasBestFriend == null ||
      filter.hasBestFriend === (pet.bestFriendRelationship != null))
  );
}

function newestFirst<T extends { readonly time: string }>(
  items: ReadonlyArray<T>,
): ReadonlyArray<T> {
  return items.toSorted((a, b) => compare(b.time, a.time));
}

function compare(a: string, b: string): number {
  return a < b ? -1 : a > b ? 1 : 0;
}
