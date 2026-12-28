import { type ConstructedField, getPromiseState } from '@isograph/runtime';
import { expect, expectTypeOf, test } from 'vitest';
import {
  checkOrFetch,
  createGraphQLStore,
  type GraphQLFetch,
  type GraphQLStore,
  type Operation,
  readLink,
  readLinks,
  readOptionalLink,
  readScalar,
} from '../src/index';

// type Query { currentUser: User!  pet(id: ID!): Pet  pets: [Pet!]! }
// type User { id: ID!  name: String!  email: String!  bestFriend: User! }
// type Pet { id: ID!  name: String!  stats: PetStats! }
// type PetStats { cuteness: Int! }

type Selections = Operation['normalizationAst'];

const scalar = (field: string) =>
  ({ kind: 'Scalar', field, args: {} }) as const;

const linked = (field: string, selections: Selections) =>
  ({ kind: 'Linked', field, args: {}, selections }) as const;

/** The request of a page that selects `currentUser { name }`. */
const pageA: Operation = {
  text: 'query { currentUser { id name } }',
  normalizationAst: [linked('currentUser', [scalar('id'), scalar('name')])],
};

/** The request of a page that selects `currentUser { name, email }`. */
const pageB: Operation = {
  text: 'query { currentUser { id name email } }',
  normalizationAst: [
    linked('currentUser', [scalar('id'), scalar('name'), scalar('email')]),
  ],
};

const rex = { data: { currentUser: { id: 'user-1', name: 'Rex' } } };

const rexWithEmail = {
  data: { currentUser: { id: 'user-1', name: 'Rex', email: 'rex@x' } },
};

type Request = Parameters<GraphQLFetch>[0];

const request = (text: string, variables: Request['variables'] = {}): string =>
  JSON.stringify({ text, variables });

/**
 * A fetch that answers a request with its entry in `answers`, and that lists
 * each request in `sent`.
 */
function fetchFrom(answers: { readonly [request: string]: Promise<unknown> }) {
  const sent: Array<Request> = [];
  const graphqlFetch: GraphQLFetch = (sentRequest) => {
    sent.push(sentRequest);
    return (
      answers[request(sentRequest.text, sentRequest.variables)] ??
      Promise.reject(new Error('The test has no answer for the request.'))
    );
  };
  return { graphqlFetch, sent };
}

/** A store into which the step of `operation` has written `answer`. */
async function storeWith(
  operation: Operation,
  answer: unknown,
): Promise<GraphQLStore> {
  const graphqlStore = createGraphQLStore();
  const arrived = Promise.resolve(answer);
  const { graphqlFetch } = fetchFrom({ [request(operation.text)]: arrived });
  checkOrFetch(operation)({ parameters: { graphqlStore, graphqlFetch } });
  await arrived;
  return graphqlStore;
}

const noCleanup = () => {};

test('the store gets or creates the cell of a field of a record', () => {
  const graphqlStore = createGraphQLStore();

  const name = graphqlStore.cell('user-1', 'name', {});

  expect(graphqlStore.cell('user-1', 'name', {})).toBe(name);
  expect(graphqlStore.cell('user-2', 'name', {})).not.toBe(name);
  expect(getPromiseState(name.getUnsafe()).kind).toBe('Pending');
});

test('the order of the arguments does not change the cell of a field', () => {
  const graphqlStore = createGraphQLStore();

  const friends = graphqlStore.cell('user-1', 'friends', {
    first: 2,
    after: 'a',
  });

  expect(graphqlStore.cell('user-1', 'friends', { after: 'a', first: 2 })).toBe(
    friends,
  );
  expect(
    graphqlStore.cell('user-1', 'friends', { first: 3, after: 'a' }),
  ).not.toBe(friends);
});

test('the step sends its request and writes the answer into the store', async () => {
  const graphqlStore = createGraphQLStore();
  const answer = Promise.withResolvers<unknown>();
  const { graphqlFetch, sent } = fetchFrom({
    [request(pageA.text)]: answer.promise,
  });
  const name = readScalar('name')({
    self: 'user-1',
    parameters: { graphqlStore },
  });

  checkOrFetch(pageA)({ parameters: { graphqlStore, graphqlFetch } });
  answer.resolve(rex);
  await answer.promise;

  expect(sent).toEqual([{ text: pageA.text, variables: {} }]);
  expect(getPromiseState(name.getUnsafe())).toEqual({
    kind: 'Ok',
    value: 'Rex',
  });
});

test('the step sends nothing when the store has every field of its request', async () => {
  const graphqlStore = await storeWith(pageA, rex);
  const { graphqlFetch, sent } = fetchFrom({});

  checkOrFetch(pageA)({ parameters: { graphqlStore, graphqlFetch } });

  expect(sent).toEqual([]);
});

test('the step sends its request when the store lacks one field', async () => {
  const graphqlStore = await storeWith(pageA, rex);
  const answer = Promise.withResolvers<unknown>();
  const { graphqlFetch, sent } = fetchFrom({
    [request(pageB.text)]: answer.promise,
  });
  const user = { self: 'user-1', parameters: { graphqlStore } };

  checkOrFetch(pageB)({ parameters: { graphqlStore, graphqlFetch } });
  const name = readScalar('name')(user).getUnsafe();
  const email = readScalar('email')(user).getUnsafe();

  expect(sent).toEqual([{ text: pageB.text, variables: {} }]);
  expect(getPromiseState(name)).toEqual({ kind: 'Ok', value: 'Rex' });
  expect(getPromiseState(email).kind).toBe('Pending');
  answer.resolve(rexWithEmail);
  expect(await email.promise).toBe('rex@x');
});

test('with one store, the answer of one page sets the cell that another page reads', async () => {
  const graphqlStore = await storeWith(pageA, rex);
  const namesOnPageA: Array<unknown> = [];
  readScalar('name')({
    self: 'user-1',
    parameters: { graphqlStore },
  }).subscribe((name) => namesOnPageA.push(getPromiseState(name)));
  const answer = Promise.resolve({
    data: { currentUser: { id: 'user-1', name: 'Max', email: 'max@x' } },
  });
  const { graphqlFetch } = fetchFrom({ [request(pageB.text)]: answer });

  checkOrFetch(pageB)({ parameters: { graphqlStore, graphqlFetch } });
  await answer;

  expect(namesOnPageA).toEqual([{ kind: 'Ok', value: 'Max' }]);
});

test('with a store each, two pages share nothing', async () => {
  const storeOfPageA = await storeWith(pageA, rex);
  const storeOfPageB = await storeWith(pageB, rexWithEmail);

  const emailOnPageA = storeOfPageA.cell('user-1', 'email', {});
  const emailOnPageB = storeOfPageB.cell('user-1', 'email', {});

  expect(getPromiseState(emailOnPageA.getUnsafe()).kind).toBe('Pending');
  expect(getPromiseState(emailOnPageB.getUnsafe())).toEqual({
    kind: 'Ok',
    value: 'rex@x',
  });
});

test('a link resolves with its record when its first value arrives', async () => {
  const graphqlStore = createGraphQLStore();
  const answer = Promise.withResolvers<unknown>();
  const { graphqlFetch } = fetchFrom({ [request(pageA.text)]: answer.promise });
  const [currentUser] = readLink('currentUser')({
    self: null,
    parameters: { graphqlStore },
  }).mergedSelectionSet((user: { readonly id: string }) => [user, noCleanup]);

  checkOrFetch(pageA)({ parameters: { graphqlStore, graphqlFetch } });

  expect(getPromiseState(currentUser).kind).toBe('Pending');
  answer.resolve(rex);
  expect(await currentUser.promise).toEqual({ id: 'user-1' });
});

test('a link keeps its first record when a later answer has another one', async () => {
  const graphqlStore = await storeWith(pageA, rex);
  const [currentUser] = readLink('currentUser')({
    self: null,
    parameters: { graphqlStore },
  }).mergedSelectionSet((user: { readonly id: string }) => [user, noCleanup]);
  const answer = Promise.resolve({
    data: { currentUser: { id: 'user-2', name: 'Max', email: 'max@x' } },
  });
  const { graphqlFetch } = fetchFrom({ [request(pageB.text)]: answer });

  checkOrFetch(pageB)({ parameters: { graphqlStore, graphqlFetch } });
  await answer;

  expect(await currentUser.promise).toEqual({ id: 'user-1' });
});

test('the arguments of a field are values of the variables of the request', async () => {
  const graphqlStore = createGraphQLStore();
  const nameOfPet: Operation = {
    text: 'query($id: ID!) { pet(id: $id) { id name } }',
    normalizationAst: [
      {
        kind: 'Linked',
        field: 'pet',
        args: { id: { kind: 'Variable', name: 'id' } },
        selections: [scalar('id'), scalar('name')],
      },
    ],
  };
  const answer = Promise.resolve({
    data: { pet: { id: 'pet-1', name: 'Tom' } },
  });
  const { graphqlFetch, sent } = fetchFrom({
    [request(nameOfPet.text, { id: 'pet-1' })]: answer,
  });

  checkOrFetch(nameOfPet)({
    parameters: { graphqlStore, graphqlFetch, id: 'pet-1' },
  });
  const [pet] = readOptionalLink('pet')({
    self: null,
    parameters: { graphqlStore, id: 'pet-1' },
  }).mergedSelectionSet((option: unknown) => [option, noCleanup]);

  expect(sent).toEqual([{ text: nameOfPet.text, variables: { id: 'pet-1' } }]);
  expect(await pet.promise).toEqual({
    kind: 'Option.Some',
    value: { id: 'pet-1' },
  });
});

test('a link that is `null` is `Option.None`', async () => {
  const noPet: Operation = {
    text: 'query { pet(id: "none") { id name } }',
    normalizationAst: [
      {
        kind: 'Linked',
        field: 'pet',
        args: { id: { kind: 'Literal', value: 'none' } },
        selections: [scalar('id'), scalar('name')],
      },
    ],
  };
  const graphqlStore = await storeWith(noPet, { data: { pet: null } });

  const [pet] = readOptionalLink('pet')({
    self: null,
    parameters: { graphqlStore, id: 'none' },
  }).mergedSelectionSet((option: unknown) => [option, noCleanup]);

  expect(await pet.promise).toEqual({ kind: 'Option.None', value: null });
});

test('a link to a list resolves with its records', async () => {
  const namesOfPets: Operation = {
    text: 'query { pets { id name } }',
    normalizationAst: [linked('pets', [scalar('id'), scalar('name')])],
  };
  const graphqlStore = await storeWith(namesOfPets, {
    data: {
      pets: [
        { id: 'pet-1', name: 'Tom' },
        { id: 'pet-2', name: 'Kit' },
      ],
    },
  });

  const [pets] = readLinks('pets')({
    self: null,
    parameters: { graphqlStore },
  }).mergedSelectionSet((pet: { readonly id: string }) => [pet, noCleanup]);

  expect(await pets.promise).toEqual([{ id: 'pet-1' }, { id: 'pet-2' }]);
});

test('a record without an ID holds its store key, which is made from its parent and its field', async () => {
  const cutenessOfPets: Operation = {
    text: 'query { pets { id stats { cuteness } } }',
    normalizationAst: [
      linked('pets', [scalar('id'), linked('stats', [scalar('cuteness')])]),
    ],
  };
  const graphqlStore = await storeWith(cutenessOfPets, {
    data: {
      pets: [
        { id: 'pet-1', stats: { cuteness: 9 } },
        { id: 'pet-2', stats: { cuteness: 7 } },
      ],
    },
  });

  const [stats] = readLink('stats')({
    self: 'pet-2',
    parameters: { graphqlStore },
  }).mergedSelectionSet((record: unknown) => [record, noCleanup]);
  const self = await stats.promise;
  const cuteness = readScalar('cuteness')({
    self,
    parameters: { graphqlStore },
  });

  expect(self).toEqual({ storeKey: expect.any(String) });
  expect(getPromiseState(cuteness.getUnsafe())).toEqual({
    kind: 'Ok',
    value: 7,
  });
});

test('a failed request is the value of each field that the store lacks', async () => {
  const graphqlStore = await storeWith(pageA, rex);
  const emailAndBestFriend: Operation = {
    text: 'query { currentUser { id name email bestFriend { id name } } }',
    normalizationAst: [
      linked('currentUser', [
        scalar('id'),
        scalar('name'),
        scalar('email'),
        linked('bestFriend', [scalar('id'), scalar('name')]),
      ]),
    ],
  };
  const error = new Error('The server is down.');
  const answer = Promise.withResolvers<unknown>();
  const { graphqlFetch } = fetchFrom({
    [request(emailAndBestFriend.text)]: answer.promise,
  });
  const user = { self: 'user-1', parameters: { graphqlStore } };
  const name = readScalar('name')(user);
  const email = readScalar('email')(user);
  const [bestFriend] = readLink('bestFriend')(user).mergedSelectionSet(
    (friend: unknown) => [friend, noCleanup],
  );

  checkOrFetch(emailAndBestFriend)({
    parameters: { graphqlStore, graphqlFetch },
  });
  answer.reject(error);

  await expect(bestFriend.promise).rejects.toBe(error);
  expect(getPromiseState(email.getUnsafe())).toEqual({ kind: 'Err', error });
  expect(getPromiseState(name.getUnsafe())).toEqual({
    kind: 'Ok',
    value: 'Rex',
  });
});

test('the store keeps the error of a failed request, and a later step sends nothing', async () => {
  const graphqlStore = createGraphQLStore();
  const error = new Error('The server is down.');
  const failing = fetchFrom({ [request(pageA.text)]: Promise.reject(error) });
  checkOrFetch(pageA)({
    parameters: { graphqlStore, graphqlFetch: failing.graphqlFetch },
  });
  const currentUser = readScalar('currentUser')({
    self: null,
    parameters: { graphqlStore },
  });
  await expect(currentUser.getUnsafe().promise).rejects.toBe(error);
  const later = fetchFrom({});

  checkOrFetch(pageA)({
    parameters: { graphqlStore, graphqlFetch: later.graphqlFetch },
  });

  expect(later.sent).toEqual([]);
});

test('an answer with `errors` is a failed request, and nothing of its `data` is written', async () => {
  const graphqlStore = createGraphQLStore();
  const answer = { ...rex, errors: [{ message: 'Not allowed.' }] };
  const { graphqlFetch } = fetchFrom({
    [request(pageA.text)]: Promise.resolve(answer),
  });
  const [currentUser] = readLink('currentUser')({
    self: null,
    parameters: { graphqlStore },
  }).mergedSelectionSet((user: unknown) => [user, noCleanup]);
  const name = graphqlStore.cell('user-1', 'name', {});

  checkOrFetch(pageA)({ parameters: { graphqlStore, graphqlFetch } });

  await expect(currentUser.promise).rejects.toBe(answer);
  expect(getPromiseState(name.getUnsafe()).kind).toBe('Pending');
});

test('an answer without `data` is a failed request', async () => {
  const graphqlStore = createGraphQLStore();
  const answer = {};
  const { graphqlFetch } = fetchFrom({
    [request(pageA.text)]: Promise.resolve(answer),
  });
  const [currentUser] = readLink('currentUser')({
    self: null,
    parameters: { graphqlStore },
  }).mergedSelectionSet((user: unknown) => [user, noCleanup]);

  checkOrFetch(pageA)({ parameters: { graphqlStore, graphqlFetch } });

  await expect(currentUser.promise).rejects.toBe(answer);
});

test('the cleanup of the step drops an answer that has not arrived', async () => {
  const graphqlStore = createGraphQLStore();
  const answer = Promise.withResolvers<unknown>();
  const { graphqlFetch } = fetchFrom({ [request(pageA.text)]: answer.promise });
  const name = readScalar('name')({
    self: 'user-1',
    parameters: { graphqlStore },
  });
  const [, cleanup] = checkOrFetch(pageA)({
    parameters: { graphqlStore, graphqlFetch },
  });

  cleanup();
  answer.resolve(rex);
  await answer.promise;

  expect(getPromiseState(name.getUnsafe()).kind).toBe('Pending');
});

test('the function of a link is the function of a field with `to`', () => {
  type User = { readonly id: string };
  type FieldOfRoot = (input: {
    readonly self: null;
    readonly parameters: { readonly graphqlStore: GraphQLStore };
  }) => ConstructedField<User>;

  expectTypeOf(readLink('currentUser')).toMatchTypeOf<FieldOfRoot>();
  expectTypeOf(readOptionalLink('pet')).toMatchTypeOf<FieldOfRoot>();
  expectTypeOf(readLinks('pets')).toMatchTypeOf<FieldOfRoot>();
});
