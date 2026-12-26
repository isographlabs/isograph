export type Species = 'CAT' | 'DOG' | 'PARROT' | 'RABBIT';

export type Pet = {
  readonly kind: 'Pet';
  readonly id: string;
  readonly name: string;
  readonly nicknames: ReadonlyArray<string>;
  readonly species: Species;
  readonly age: number;
  readonly tagline: string;
  readonly favoritePhrase: string | null;
  readonly stats: PetStats | null;
  readonly allergies: ReadonlyArray<string> | null;
  readonly weightHistory: ReadonlyArray<number | null> | null;
  readonly ownerIds: ReadonlyArray<string>;
  readonly bestFriendRelationship: BestFriendRelationship | null;
  readonly clinicId: string | null;
};

type PetStats = {
  readonly intelligence: number;
  readonly cuteness: number;
  readonly hunger: number;
  readonly sociability: number;
  readonly energy: number;
};

export type BestFriendRelationship = {
  readonly bestFriendId: string;
  readonly since: string;
};

export type Person = {
  readonly kind: 'Person';
  readonly id: string;
  readonly name: string;
};

export type Clinic = {
  readonly kind: 'Clinic';
  readonly id: string;
  readonly name: string;
  readonly address: {
    readonly street: string;
    readonly city: string;
    readonly postalCode: string | null;
  };
};

export type CheckIn = {
  readonly kind: 'CheckIn';
  readonly id: string;
  readonly petId: string;
  readonly time: string;
  readonly location: string;
};

export type VetVisit = {
  readonly kind: 'VetVisit';
  readonly id: string;
  readonly petId: string;
  readonly time: string;
  readonly clinicId: string;
  readonly reason: string;
};

export type BlogPost = {
  readonly kind: 'BlogPost';
  readonly id: string;
  readonly authorId: string;
  readonly time: string;
  readonly title: string;
  readonly content: string;
  readonly petIds: ReadonlyArray<string>;
};

export type Comment = {
  readonly kind: 'Comment';
  readonly id: string;
  readonly authorId: string;
  readonly postId: string;
  readonly text: string;
};

export type Advertisement = {
  readonly kind: 'Advertisement';
  readonly id: string;
  readonly advertiser: string;
  readonly message: string;
};

export type Data = {
  readonly pets: Map<string, Pet>;
  readonly people: Map<string, Person>;
  readonly clinics: Map<string, Clinic>;
  readonly checkIns: Map<string, CheckIn>;
  readonly vetVisits: Map<string, VetVisit>;
  readonly posts: Map<string, BlogPost>;
  readonly comments: Map<string, Comment>;
  readonly advertisements: Map<string, Advertisement>;
};

export const viewerId = 'person-1';

export function createData(): Data {
  return {
    pets: byId(pets),
    people: byId(people),
    clinics: byId(clinics),
    checkIns: byId(checkIns),
    vetVisits: byId(vetVisits),
    posts: byId(posts),
    comments: byId(comments),
    advertisements: byId(advertisements),
  };
}

function byId<T extends { readonly id: string }>(
  items: ReadonlyArray<T>,
): Map<string, T> {
  return new Map(items.map((item) => [item.id, item]));
}

const pets: ReadonlyArray<Pet> = [
  {
    kind: 'Pet',
    id: 'pet-1',
    name: 'Makayla',
    nicknames: ['Princess', 'Your Highness'],
    species: 'DOG',
    age: 16,
    tagline: 'The OG',
    favoritePhrase: "Don't bother me!",
    stats: {
      intelligence: 100,
      cuteness: 50,
      hunger: 67,
      sociability: 4,
      energy: 10,
    },
    allergies: ['chicken', 'grass'],
    weightHistory: [8.4, 8.3, null, 8.3, 8.1, 8.2],
    ownerIds: ['person-1', 'person-2'],
    bestFriendRelationship: {
      bestFriendId: 'pet-2',
      since: '2019-05-04T12:00:00.000Z',
    },
    clinicId: 'clinic-1',
  },
  {
    kind: 'Pet',
    id: 'pet-2',
    name: 'Mimi',
    nicknames: ['Mimcia'],
    species: 'CAT',
    age: 21,
    tagline: 'The lost one',
    favoritePhrase: null,
    stats: {
      intelligence: 90,
      cuteness: 40,
      hunger: 30,
      sociability: 14,
      energy: 12,
    },
    allergies: [],
    weightHistory: [4.6, 4.5, 4.5, 4.4, null, null],
    ownerIds: ['person-1'],
    bestFriendRelationship: {
      bestFriendId: 'pet-1',
      since: '2019-05-04T12:00:00.000Z',
    },
    clinicId: 'clinic-1',
  },
  {
    kind: 'Pet',
    id: 'pet-3',
    name: 'Henry',
    nicknames: ['Booboo'],
    species: 'DOG',
    age: 7,
    tagline: 'The lazy one',
    favoritePhrase: 'It would be too much effort to utter a phrase.',
    stats: {
      intelligence: 30,
      cuteness: 35,
      hunger: 100,
      sociability: 8,
      energy: 4,
    },
    allergies: ['exercise'],
    weightHistory: [19.8, 20.1, 20.3, 20.4, 20.4, 20.9],
    ownerIds: ['person-2'],
    bestFriendRelationship: {
      bestFriendId: 'pet-1',
      since: '2023-11-20T08:15:00.000Z',
    },
    clinicId: 'clinic-1',
  },
  {
    kind: 'Pet',
    id: 'pet-4',
    name: 'Tiberius',
    nicknames: [],
    species: 'CAT',
    age: 3,
    tagline: 'The golden child',
    favoritePhrase: "I'll get that laser pointer, you just watch!",
    stats: {
      intelligence: 95,
      cuteness: 55,
      hunger: 30,
      sociability: 22,
      energy: 45,
    },
    allergies: null,
    weightHistory: null,
    ownerIds: ['person-2', 'person-3'],
    bestFriendRelationship: null,
    clinicId: 'clinic-2',
  },
  {
    kind: 'Pet',
    id: 'pet-5',
    name: 'Kiki',
    nicknames: [],
    species: 'CAT',
    age: 8,
    tagline: 'The troublemaker',
    favoritePhrase: null,
    stats: null,
    allergies: null,
    weightHistory: null,
    ownerIds: ['person-3'],
    bestFriendRelationship: {
      bestFriendId: 'pet-6',
      since: '2024-02-29T17:45:00.000Z',
    },
    clinicId: null,
  },
  {
    kind: 'Pet',
    id: 'pet-6',
    name: 'Rezor',
    nicknames: [],
    species: 'DOG',
    age: 12,
    tagline: 'The defender',
    favoritePhrase: null,
    stats: null,
    allergies: null,
    weightHistory: [31.5, null, null, 30.9, null, 31.2],
    ownerIds: ['person-3'],
    bestFriendRelationship: null,
    clinicId: 'clinic-2',
  },
  {
    kind: 'Pet',
    id: 'pet-7',
    name: 'Waffles',
    nicknames: ['Waffle Iron'],
    species: 'RABBIT',
    age: 2,
    tagline: 'The one behind the sofa',
    favoritePhrase: 'That cable was already broken.',
    stats: {
      intelligence: 60,
      cuteness: 98,
      hunger: 85,
      sociability: 40,
      energy: 75,
    },
    allergies: [],
    weightHistory: [1.7, 1.8, 1.8, 1.9, 1.9, 2],
    ownerIds: ['person-4'],
    bestFriendRelationship: {
      bestFriendId: 'pet-8',
      since: '2025-04-01T10:00:00.000Z',
    },
    clinicId: 'clinic-2',
  },
  {
    kind: 'Pet',
    id: 'pet-8',
    name: 'Clover',
    nicknames: [],
    species: 'RABBIT',
    age: 4,
    tagline: 'The gardener',
    favoritePhrase: null,
    stats: {
      intelligence: 45,
      cuteness: 92,
      hunger: 90,
      sociability: 70,
      energy: 50,
    },
    allergies: null,
    weightHistory: null,
    ownerIds: ['person-4'],
    bestFriendRelationship: {
      bestFriendId: 'pet-7',
      since: '2025-04-01T10:00:00.000Z',
    },
    clinicId: 'clinic-2',
  },
  {
    kind: 'Pet',
    id: 'pet-9',
    name: 'Mango',
    nicknames: ['The Alarm Clock', 'Mangolito'],
    species: 'PARROT',
    age: 19,
    tagline: 'The one who repeats everything',
    favoritePhrase: 'The one who repeats everything!',
    stats: {
      intelligence: 88,
      cuteness: 61,
      hunger: 40,
      sociability: 99,
      energy: 93,
    },
    allergies: ['avocado'],
    weightHistory: [0.4, 0.4, 0.4, 0.4, 0.4, 0.4],
    ownerIds: ['person-5'],
    bestFriendRelationship: {
      bestFriendId: 'pet-10',
      since: '2022-08-13T06:00:00.000Z',
    },
    clinicId: 'clinic-1',
  },
  {
    kind: 'Pet',
    id: 'pet-10',
    name: 'Pepper',
    nicknames: [],
    species: 'CAT',
    age: 6,
    tagline: 'The one who watches the parrot',
    favoritePhrase: 'I only want to talk to him.',
    stats: {
      intelligence: 82,
      cuteness: 47,
      hunger: 78,
      sociability: 15,
      energy: 66,
    },
    allergies: null,
    weightHistory: null,
    ownerIds: ['person-5'],
    bestFriendRelationship: null,
    clinicId: null,
  },
  {
    kind: 'Pet',
    id: 'pet-11',
    name: 'Biscuit',
    nicknames: ['Crumbs'],
    species: 'DOG',
    age: 1,
    tagline: 'The new one',
    favoritePhrase: 'Is this food?',
    stats: {
      intelligence: 12,
      cuteness: 100,
      hunger: 100,
      sociability: 100,
      energy: 100,
    },
    allergies: [],
    weightHistory: [null, null, 3.1, 4.8, 6.6, 8.3],
    ownerIds: ['person-1', 'person-5'],
    bestFriendRelationship: {
      bestFriendId: 'pet-3',
      since: '2026-01-10T15:30:00.000Z',
    },
    clinicId: 'clinic-1',
  },
  {
    kind: 'Pet',
    id: 'pet-12',
    name: 'Ziggy',
    nicknames: [],
    species: 'PARROT',
    age: 9,
    tagline: 'The quiet one',
    favoritePhrase: null,
    stats: null,
    allergies: null,
    weightHistory: null,
    ownerIds: [],
    bestFriendRelationship: null,
    clinicId: null,
  },
];

const people: ReadonlyArray<Person> = [
  { kind: 'Person', id: 'person-1', name: 'Nora' },
  { kind: 'Person', id: 'person-2', name: 'Felix' },
  { kind: 'Person', id: 'person-3', name: 'Ines' },
  { kind: 'Person', id: 'person-4', name: 'Otto' },
  { kind: 'Person', id: 'person-5', name: 'Mina' },
];

const clinics: ReadonlyArray<Clinic> = [
  {
    kind: 'Clinic',
    id: 'clinic-1',
    name: 'The Cold Thermometer',
    address: {
      street: '1 Example Street',
      city: 'Sampleton',
      postalCode: '00001',
    },
  },
  {
    kind: 'Clinic',
    id: 'clinic-2',
    name: 'The Brave Patient',
    address: {
      street: '2 Example Street',
      city: 'Testville',
      postalCode: null,
    },
  },
];

const checkIns: ReadonlyArray<CheckIn> = [
  {
    kind: 'CheckIn',
    id: 'check-in-1',
    petId: 'pet-1',
    time: '2026-03-14T07:00:00.000Z',
    location: 'Water bowl',
  },
  {
    kind: 'CheckIn',
    id: 'check-in-2',
    petId: 'pet-1',
    time: '2026-03-14T08:00:00.000Z',
    location: 'Doggie bed',
  },
  {
    kind: 'CheckIn',
    id: 'check-in-3',
    petId: 'pet-1',
    time: '2026-03-14T10:30:00.000Z',
    location: 'Food bowl',
  },
  {
    kind: 'CheckIn',
    id: 'check-in-4',
    petId: 'pet-1',
    time: '2026-03-14T13:30:00.000Z',
    location: 'The sunshine',
  },
  {
    kind: 'CheckIn',
    id: 'check-in-5',
    petId: 'pet-1',
    time: '2026-03-14T16:10:00.000Z',
    location: 'Couch',
  },
  {
    kind: 'CheckIn',
    id: 'check-in-6',
    petId: 'pet-1',
    time: '2026-03-14T21:00:00.000Z',
    location: 'Dreamland',
  },
  {
    kind: 'CheckIn',
    id: 'check-in-7',
    petId: 'pet-2',
    time: '2026-02-02T03:00:00.000Z',
    location: 'Taco stand',
  },
  {
    kind: 'CheckIn',
    id: 'check-in-8',
    petId: 'pet-3',
    time: '2026-03-13T09:00:00.000Z',
    location: 'Crevice between couches',
  },
  {
    kind: 'CheckIn',
    id: 'check-in-9',
    petId: 'pet-4',
    time: '2026-03-12T13:00:00.000Z',
    location: 'Top of the bookshelf',
  },
  {
    kind: 'CheckIn',
    id: 'check-in-10',
    petId: 'pet-4',
    time: '2026-03-12T15:00:00.000Z',
    location: 'Hallway',
  },
  {
    kind: 'CheckIn',
    id: 'check-in-11',
    petId: 'pet-7',
    time: '2026-03-11T18:20:00.000Z',
    location: 'Behind the sofa',
  },
  {
    kind: 'CheckIn',
    id: 'check-in-12',
    petId: 'pet-9',
    time: '2026-03-14T05:00:00.000Z',
    location: 'Next to your ear',
  },
  {
    kind: 'CheckIn',
    id: 'check-in-13',
    petId: 'pet-11',
    time: '2026-03-14T11:45:00.000Z',
    location: 'Dog park',
  },
];

const vetVisits: ReadonlyArray<VetVisit> = [
  {
    kind: 'VetVisit',
    id: 'vet-visit-1',
    petId: 'pet-1',
    time: '2025-10-06T14:30:00.000Z',
    clinicId: 'clinic-1',
    reason: 'Allergy test',
  },
  {
    kind: 'VetVisit',
    id: 'vet-visit-2',
    petId: 'pet-1',
    time: '2026-03-14T14:30:00.000Z',
    clinicId: 'clinic-1',
    reason: 'Yearly checkup',
  },
  {
    kind: 'VetVisit',
    id: 'vet-visit-3',
    petId: 'pet-3',
    time: '2026-01-19T09:00:00.000Z',
    clinicId: 'clinic-1',
    reason: 'Ate a sock',
  },
  {
    kind: 'VetVisit',
    id: 'vet-visit-4',
    petId: 'pet-3',
    time: '2026-01-26T09:00:00.000Z',
    clinicId: 'clinic-1',
    reason: 'Ate the other sock',
  },
  {
    kind: 'VetVisit',
    id: 'vet-visit-5',
    petId: 'pet-7',
    time: '2025-12-01T11:00:00.000Z',
    clinicId: 'clinic-2',
    reason: 'Teeth',
  },
];

const posts: ReadonlyArray<BlogPost> = [
  {
    kind: 'BlogPost',
    id: 'post-1',
    authorId: 'person-2',
    time: '2026-01-27T19:00:00.000Z',
    title: 'We are out of socks',
    content: 'He looked me in the eye while he did it.',
    petIds: ['pet-3'],
  },
  {
    kind: 'BlogPost',
    id: 'post-2',
    authorId: 'person-5',
    time: '2026-02-15T06:10:00.000Z',
    title: 'How to live with a parrot',
    content: 'Get up at five. You have no choice.',
    petIds: ['pet-9', 'pet-10'],
  },
  {
    kind: 'BlogPost',
    id: 'post-3',
    authorId: 'person-1',
    time: '2026-03-14T12:00:00.000Z',
    title: 'Biscuit goes to the dog park',
    content: 'He met every dog, every person and one very patient duck.',
    petIds: ['pet-11'],
  },
  {
    kind: 'BlogPost',
    id: 'post-4',
    authorId: 'person-4',
    time: '2026-03-11T20:00:00.000Z',
    title: 'Why the lamp does not work',
    content: 'I found the cable. I found Waffles next to the cable.',
    petIds: ['pet-7', 'pet-8'],
  },
];

const comments: ReadonlyArray<Comment> = [
  {
    kind: 'Comment',
    id: 'comment-1',
    authorId: 'person-1',
    postId: 'post-1',
    text: 'Both socks?',
  },
  {
    kind: 'Comment',
    id: 'comment-2',
    authorId: 'person-2',
    postId: 'post-1',
    text: 'Both socks.',
  },
  {
    kind: 'Comment',
    id: 'comment-3',
    authorId: 'person-3',
    postId: 'post-3',
    text: 'How is the duck?',
  },
];

const advertisements: ReadonlyArray<Advertisement> = [
  {
    kind: 'Advertisement',
    id: 'advertisement-1',
    advertiser: 'The Imaginary Bone Shop',
    message: 'Bones that nobody has buried yet',
  },
  {
    kind: 'Advertisement',
    id: 'advertisement-2',
    advertiser: 'Socks by the Dozen',
    message: 'Do you have a dog? You need more socks.',
  },
];
