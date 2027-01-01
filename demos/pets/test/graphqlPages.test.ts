import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import { onNextChangeToRecord, type DataId } from '@isograph/store';
import { describe, expect, test, vi } from 'vitest';
import type { GraphQLFetch } from '../src/__isograph/plugins/graphql/fetch';
import { createServer, createStore, loadFn, show } from './fixture';

const fixture = 'graphql-several-pages';
const HOME_PAGE = 'fn() => HomePage';
const AGE_PAGE = 'fn() => AgePage';
const PET_PAGE = 'fn(id: String) => PetPage(id)';

type Pet = {
  readonly id: string;
  readonly name: string;
  readonly age?: number;
  readonly friend?: Pet;
};
const makayla: Pet = { id: '1', name: 'Makayla', age: 11 };
const mimi: Pet = { id: '2', name: 'Mimi', age: 7 };
const henry: Pet = { id: '3', name: 'Henry', age: 4 };

const pending = { kind: 'Async.Pending', value: expect.any(Promise) };
/** The value of a `match` has the object of the arm, which is empty. */
const pendingMatch = { kind: 'Async.Pending', value: {} };
const ok = (value: unknown) => ({
  kind: 'Async.Ready',
  value: { kind: 'Result.Ok', value },
});
const some = (value: unknown) => ({ kind: 'Option.Some', value });
const noneMatch = { kind: 'Option.None', value: {} };

const names = (...pets: ReadonlyArray<Pet>) => ({
  pets: ok(pets.map(({ id, name }) => ({ id, PetCard: { name: ok(name) } }))),
});

const ages = (...pets: ReadonlyArray<Pet>) => ({
  pets: ok(pets.map(({ id, age }) => ({ id, age: ok(some(age)) }))),
});

const petPage = ({ name, friend }: Pet) => ({
  pet: ok(
    some({
      PetCard: { name: ok(name) },
      friend: ok(
        friend == null
          ? noneMatch
          : some({ id: friend.id, name: ok(friend.name) }),
      ),
      loadAge: expect.any(Function),
    }),
  ),
});

type Request = {
  readonly answer: (rootValue: unknown) => Promise<void>;
  readonly answerWith: (body: unknown) => Promise<void>;
  readonly fail: (error: unknown) => Promise<void>;
};

async function createApp(project = fixture) {
  const { graphqlStore, contents } = await createStore(project);
  const requests: Array<Request> = [];
  const graphqlFetch: GraphQLFetch = (text, variables) => {
    const response = Promise.withResolvers<unknown>();
    const id = String(requests.length + 1) as DataId;
    const written = () => {
      const request = [...graphqlStore.retention.retainedQueries].find(
        ({ root }) => root.__link === id,
      );
      if (request !== undefined)
        return onNextChangeToRecord(graphqlStore, request.root);
      return new Promise<void>((done) => setTimeout(done));
    };
    requests.push({
      answer: (rootValue) => {
        const changed = written();
        response.resolve(createServer(project, rootValue)(text, variables));
        return changed;
      },
      answerWith: (body) => {
        const changed = written();
        response.resolve(body);
        return changed;
      },
      fail: (error) => {
        const changed = written();
        response.reject(error);
        return changed;
      },
    });
    return response.promise;
  };
  return {
    open: async (fn: string, ...args: ReadonlyArray<unknown>) => {
      const call = await loadFn(project, fn);
      const [page, dispose] = call({ graphqlStore, graphqlFetch }, ...args);
      const { root } = [...graphqlStore.retention.retainedQueries].at(-1)!;
      const requestRecord =
        graphqlStore.store.data[root.__typename]?.[root.__link];
      return { page, dispose, request: requests.at(-1)!, requestRecord };
    },
    requests,
    contents,
  };
}

function loadAgeOf(page: unknown) {
  const { pet } = show(page) as {
    readonly pet: {
      readonly value: {
        readonly value: {
          readonly value: {
            readonly loadAge: () => ItemCleanupPair<unknown>;
          };
        };
      };
    };
  };
  return pet.value.value.value.loadAge;
}

describe('the store before the page opens', () => {
  test('a page waits for a link that the store does not have', async () => {
    const { open } = await createApp();
    const home = await open(HOME_PAGE);
    await home.request.answer({ pets: [makayla] });
    const { page, request } = await open(PET_PAGE, '1');
    expect(show(page)).toEqual({ pet: pendingMatch });

    await request.answer({ pet: makayla });
    expect(show(page)).toEqual(petPage(makayla));
  });

  test('a page shows the objects that the store has and waits for their other fields', async () => {
    const { open } = await createApp();
    const home = await open(HOME_PAGE);
    await home.request.answer({ pets: [makayla, mimi] });
    const { page, request } = await open(AGE_PAGE);
    expect(show(page)).toEqual({
      pets: ok([
        { id: '1', age: pending },
        { id: '2', age: pending },
      ]),
    });

    await request.answer({ pets: [makayla, mimi] });
    expect(show(page)).toEqual(ages(makayla, mimi));
    expect(show(home.page)).toEqual(names(makayla, mimi));
  });

  test('a call with other arguments does not show the object of the first call', async () => {
    const { open } = await createApp();
    const first = await open(PET_PAGE, '1');
    await first.request.answer({ pet: makayla });
    const second = await open(PET_PAGE, '2');
    expect(show(second.page)).toEqual({ pet: pendingMatch });

    await second.request.answer({ pet: mimi });
    expect(show(second.page)).toEqual(petPage(mimi));
    expect(show(first.page)).toEqual(petPage(makayla));
  });

  test.each([
    { change: 'longer', pets: [makayla, mimi, henry] },
    { change: 'shorter', pets: [makayla] },
    { change: 'empty', pets: [] },
    { change: 'in another order', pets: [mimi, makayla] },
    { change: 'with another object', pets: [makayla, henry] },
    {
      change: 'with another name',
      pets: [makayla, { ...mimi, name: 'Kiki' }],
    },
  ])(
    'a list that is $change in the next response changes on both pages',
    async ({ pets }) => {
      const { open } = await createApp();
      const first = await open(HOME_PAGE);
      await first.request.answer({ pets: [makayla, mimi] });
      const second = await open(HOME_PAGE);
      expect(show(second.page)).toEqual(names(makayla, mimi));

      await second.request.answer({ pets });
      expect(show(first.page)).toEqual(names(...pets));
      expect(show(second.page)).toEqual(names(...pets));
    },
  );

  test('a list that is empty at first has the objects of the next response', async () => {
    const { open } = await createApp();
    const first = await open(HOME_PAGE);
    await first.request.answer({ pets: [] });
    const second = await open(HOME_PAGE);
    await second.request.answer({ pets: [makayla] });
    expect(show(first.page)).toEqual(names(makayla));
  });

  test.each([
    { change: 'another object', before: mimi, after: henry },
    { change: 'no object', before: mimi, after: undefined },
    { change: 'an object for the first time', before: undefined, after: mimi },
  ])(
    'a link that has $change in the next response changes on both pages',
    async ({ before, after }) => {
      const { open } = await createApp();
      const first = await open(PET_PAGE, '1');
      await first.request.answer({ pet: { ...makayla, friend: before } });
      const second = await open(PET_PAGE, '1');
      expect(show(second.page)).toEqual(
        petPage({ ...makayla, friend: before }),
      );

      await second.request.answer({ pet: { ...makayla, friend: after } });
      expect(show(first.page)).toEqual(petPage({ ...makayla, friend: after }));
      expect(show(second.page)).toEqual(petPage({ ...makayla, friend: after }));
    },
  );

  test('a page waits for the fields of an object that the response of another page adds to its list', async () => {
    const { open } = await createApp();
    const home = await open(HOME_PAGE);
    await home.request.answer({ pets: [makayla] });
    const other = await open(AGE_PAGE);
    await other.request.answer({ pets: [henry, makayla] });
    expect(show(home.page)).toEqual({
      pets: ok([
        { id: '3', PetCard: { name: pending } },
        { id: '1', PetCard: { name: ok('Makayla') } },
      ]),
    });

    const again = await open(HOME_PAGE);
    await again.request.answer({ pets: [henry, makayla] });
    expect(show(home.page)).toEqual(names(henry, makayla));
  });

  test('an object that comes back to a list has the values from before', async () => {
    const { open } = await createApp();
    const home = await open(HOME_PAGE);
    await home.request.answer({ pets: [makayla, mimi] });
    const second = await open(AGE_PAGE);
    await second.request.answer({ pets: [makayla] });
    const third = await open(AGE_PAGE);
    await third.request.answer({ pets: [mimi, makayla] });
    expect(show(home.page)).toEqual(names(mimi, makayla));
  });
});

describe('changes of a page', () => {
  const petsOf = (page: unknown) =>
    (page as { readonly pets: ReadonlyCell<unknown> }).pets;

  test('a component learns about a new value of its field and not about an equal one', async () => {
    const { open } = await createApp();
    const { page, request } = await open(HOME_PAGE);
    await request.answer({ pets: [makayla] });
    const onChange = vi.fn();
    petsOf(page).subscribe(onChange);

    const second = await open(HOME_PAGE);
    await second.request.answer({ pets: [makayla] });
    expect(onChange).not.toHaveBeenCalled();
    const third = await open(HOME_PAGE);
    await third.request.answer({ pets: [mimi] });
    expect(onChange).toHaveBeenCalledOnce();
  });

  test('a component that learns about a new list finds the fields of its objects', async () => {
    const { open } = await createApp();
    const { page, request } = await open(HOME_PAGE);
    await request.answer({ pets: [makayla] });
    const shown: Array<unknown> = [];
    petsOf(page).subscribe(() => shown.push(show(page)));
    const second = await open(HOME_PAGE);
    await second.request.answer({ pets: [mimi, henry] });
    expect(shown).toEqual([names(mimi, henry)]);
  });

  test('a page does not follow the store after its cleanup', async () => {
    const { open } = await createApp();
    const { page, dispose, request } = await open(HOME_PAGE);
    await request.answer({ pets: [makayla] });
    dispose();
    const second = await open(HOME_PAGE);
    await second.request.answer({ pets: [mimi] });
    expect(show(page)).toEqual(names(makayla));
  });

  test('the nested fn of an object that a link no longer leads to throws, and the one of the new object works', async () => {
    const { open, requests } = await createApp();
    const { page, request } = await open(PET_PAGE, 'the best one');
    await request.answer({ pet: makayla });
    const loadAge = loadAgeOf(page);
    const second = await open(PET_PAGE, 'the best one');
    await second.request.answer({ pet: mimi });
    expect(show(page)).toEqual(petPage(mimi));
    expect(loadAge).toThrow(
      'A `fn` in a selection set was called after the values of that selection set were cleaned up.',
    );

    const [age] = loadAgeOf(page)();
    await requests.at(-1)!.answer({ node: { __typename: 'Pet', ...mimi } });
    expect(show(age)).toEqual(ok(some(7)));
  });
});

describe('the response', () => {
  test.each([
    { content: 'only errors', body: { errors: ['No.'] } },
    {
      content: 'errors and data that is null',
      body: { data: null, errors: ['No.'] },
    },
    {
      content: 'errors and data',
      body: { data: { pets: [makayla] }, errors: ['No.'] },
    },
  ])('the request fails if the body has $content', async ({ body }) => {
    const { open } = await createApp();
    const { page, request, requestRecord } = await open(HOME_PAGE);
    await request.answerWith(body);
    expect(requestRecord).toMatchObject({ state: 'Failure' });
    expect(show(page)).toEqual({ pets: pending });
  });

  test.each([
    { problem: 'is empty', body: {} },
    { problem: 'has data that is null and no errors', body: { data: null } },
    { problem: 'is null', body: null },
    { problem: 'is not an object', body: 'Bad gateway' },
  ])('the request fails if the body $problem', async ({ body }) => {
    const { open } = await createApp();
    const { page, request, requestRecord } = await open(HOME_PAGE);
    await request.answerWith(body);
    expect(requestRecord).toMatchObject({ state: 'Failure' });
    expect(show(page)).toEqual({ pets: pending });
  });

  test('a response that omits a selected age leaves the cached age or waits for a later write', async () => {
    const { open } = await createApp();
    const first = await open(AGE_PAGE);
    await first.request.answer({ pets: [makayla] });
    const { page, request } = await open(AGE_PAGE);
    await request.answerWith({ data: { pets: [{ id: '1' }, { id: '2' }] } });
    expect(show(page)).toEqual({
      pets: ok([
        { id: '1', age: ok(some(11)) },
        { id: '2', age: pending },
      ]),
    });
    const later = await open(AGE_PAGE);
    await later.request.answer({ pets: [makayla, mimi] });
    expect(show(page)).toEqual(ages(makayla, mimi));
  });

  test('a rejected fetch fails its request while the page waits for missing data', async () => {
    const { open } = await createApp();
    const { page, request, requestRecord } = await open(HOME_PAGE);
    await request.fail(new Error('No network.'));
    expect(requestRecord).toMatchObject({ state: 'Failure' });
    expect(show(page)).toEqual({ pets: pending });
  });

  test('an error that graphqlFetch throws before it returns reaches the caller of the top-level fn', async () => {
    const { graphqlStore } = await createStore(fixture);
    const call = await loadFn(fixture, HOME_PAGE);
    const graphqlFetch = () => {
      throw new Error('No network.');
    };
    expect(() => call({ graphqlStore, graphqlFetch })).toThrow('No network.');
  });

  test('a page keeps its values if a later request fails', async () => {
    const { open } = await createApp();
    const first = await open(HOME_PAGE);
    await first.request.answer({ pets: [makayla] });
    const second = await open(HOME_PAGE);
    await second.request.fail(new Error('No network.'));
    expect(show(first.page)).toEqual(names(makayla));
    expect(show(second.page)).toEqual(names(makayla));
  });

  test('a failed request leaves cached fields ready and missing fields pending', async () => {
    const { open } = await createApp();
    const home = await open(HOME_PAGE);
    await home.request.answer({ pets: [makayla] });
    const { page, request } = await open(AGE_PAGE);
    await request.fail(new Error('No network.'));
    expect(show(page)).toEqual({
      pets: ok([{ id: '1', age: pending }]),
    });
    expect(show(home.page)).toEqual(names(makayla));
  });

  test('a successful retry supplies missing fields on both pages', async () => {
    const { open } = await createApp();
    const first = await open(HOME_PAGE);
    await first.request.fail(new Error('No network.'));
    const second = await open(HOME_PAGE);
    expect(show(first.page)).toEqual({ pets: pending });
    expect(show(second.page)).toEqual({ pets: pending });

    await second.request.answer({ pets: [makayla] });
    expect(show(first.page)).toEqual(names(makayla));
    expect(show(second.page)).toEqual(names(makayla));
  });

  test('a page shows that an object no longer exists', async () => {
    const { open } = await createApp();
    const home = await open(HOME_PAGE);
    await home.request.answer({ pets: [makayla] });
    const first = await open(PET_PAGE, '1');
    await first.request.answer({ pet: makayla });
    const second = await open(PET_PAGE, '1');
    await second.request.answer({ pet: null });
    expect(show(first.page)).toEqual({ pet: ok(noneMatch) });
    expect(show(second.page)).toEqual({ pet: ok(noneMatch) });
    expect(show(home.page)).toEqual(names(makayla));
  });

  test('a nested fn waits for a missing age when the server returns a null node', async () => {
    const { open, requests } = await createApp();
    const { page, request } = await open(PET_PAGE, '1');
    await request.answer({ pet: makayla });
    const [age] = loadAgeOf(page)();
    await requests[1]!.answer({ node: null });
    expect(show(age)).toEqual(pending);
    expect(show(page)).toEqual(petPage(makayla));
  });
});

describe('time', () => {
  test('a failed combined request leaves the count and the null node from another call readable', async () => {
    const { open, requests, contents } = await createApp(
      'graphql-fn-with-two-requests',
    );
    const { page, request, dispose } = await open('fn() => Page');
    await request.answer({ pets: [makayla] });
    type Pets = ReadonlyArray<{
      readonly load: () => ItemCleanupPair<unknown>;
    }>;
    const { pets } = show(page) as {
      readonly pets: { readonly value: { readonly value: Pets } };
    };
    const { load } = pets.value.value[0]!;
    const [first, disposeFirst] = load();
    const [second, disposeSecond] = load();
    await requests[2]!.answer({ count: 2, node: null });
    await requests[1]!.fail(new Error('No network.'));
    const data = { age: pending, root: { count: ok(2) } };
    expect(show(first)).toEqual(data);
    expect(show(second)).toEqual(data);
    expect(contents()).toMatchObject({
      $Request: { '2': { state: 'Failure' }, '3': { state: 'Success' } },
      Query: { __ROOT: { 'node:id="1"': null } },
    });
    disposeFirst();
    disposeSecond();
    dispose();
  });

  test('a missing age stays pending across a failed lookup and a successful null lookup', async () => {
    const { open, requests } = await createApp();
    const { page, request } = await open(PET_PAGE, '1');
    await request.answer({ pet: makayla });
    const loadAge = loadAgeOf(page);
    const [age] = loadAge();
    loadAge();
    await requests[1]!.fail(new Error('No network.'));
    expect(show(age)).toEqual(pending);
    await requests[2]!.answer({ node: null });
    expect(show(age)).toEqual(pending);
  });

  test('a response that arrives after the cleanup is not in the store', async () => {
    const { open } = await createApp();
    const first = await open(HOME_PAGE);
    first.dispose();
    await first.request.answer({ pets: [makayla] });
    const second = await open(HOME_PAGE);
    expect(show(second.page)).toEqual({ pets: pending });

    await second.request.answer({ pets: [mimi] });
    expect(show(second.page)).toEqual(names(mimi));
  });

  test('a failure that arrives after the cleanup does not reach another page', async () => {
    const { open } = await createApp();
    const first = await open(HOME_PAGE);
    const second = await open(HOME_PAGE);
    first.dispose();
    await first.request.fail(new Error('No network.'));
    expect(show(second.page)).toEqual({ pets: pending });
  });

  test('the response of another page can be the first one', async () => {
    const { open } = await createApp();
    const home = await open(HOME_PAGE);
    const other = await open(AGE_PAGE);
    await other.request.answer({ pets: [makayla] });
    expect(show(other.page)).toEqual(ages(makayla));
    expect(show(home.page)).toEqual({
      pets: ok([{ id: '1', PetCard: { name: pending } }]),
    });

    await home.request.answer({ pets: [makayla] });
    expect(show(home.page)).toEqual(names(makayla));
    expect(show(other.page)).toEqual(ages(makayla));
  });

  test('two calls of a top-level fn with different arguments can have their responses in the other order', async () => {
    const { open } = await createApp();
    const first = await open(PET_PAGE, '1');
    const second = await open(PET_PAGE, '2');
    await second.request.answer({ pet: mimi });
    expect(show(first.page)).toEqual({ pet: pendingMatch });
    await first.request.answer({ pet: makayla });
    expect(show(first.page)).toEqual(petPage(makayla));
    expect(show(second.page)).toEqual(petPage(mimi));
  });

  test('two calls of a top-level fn both show the response that arrives last', async () => {
    const { open } = await createApp();
    const first = await open(HOME_PAGE);
    const second = await open(HOME_PAGE);
    await second.request.answer({ pets: [mimi] });
    expect(show(first.page)).toEqual(names(mimi));
    await first.request.answer({ pets: [makayla] });
    expect(show(first.page)).toEqual(names(makayla));
    expect(show(second.page)).toEqual(names(makayla));
  });

  test('two responses that arrive at the same moment are both in the store', async () => {
    const { open } = await createApp();
    const home = await open(HOME_PAGE);
    const other = await open(AGE_PAGE);
    await Promise.all([
      home.request.answer({ pets: [makayla] }),
      other.request.answer({ pets: [makayla, mimi] }),
    ]);
    expect(show(other.page)).toEqual(ages(makayla, mimi));
    expect(show(home.page)).toEqual({
      pets: ok([
        { id: '1', PetCard: { name: ok('Makayla') } },
        { id: '2', PetCard: { name: pending } },
      ]),
    });
  });

  test('two responses with different lists at the same moment both reach the page', async () => {
    const { open } = await createApp();
    const first = await open(HOME_PAGE);
    const second = await open(HOME_PAGE);
    await Promise.all([
      first.request.answer({ pets: [makayla] }),
      second.request.answer({ pets: [mimi, henry] }),
    ]);
    expect(show(first.page)).toEqual(names(mimi, henry));
    expect(show(second.page)).toEqual(names(mimi, henry));
  });

  test('the cleanup of one of two calls leaves the other one', async () => {
    const { open } = await createApp();
    const first = await open(HOME_PAGE);
    const second = await open(HOME_PAGE);
    first.dispose();
    await second.request.answer({ pets: [makayla] });
    expect(show(second.page)).toEqual(names(makayla));
  });

  test('a page waits for data when an overlapping request fails', async () => {
    const { open } = await createApp();
    const first = await open(HOME_PAGE);
    const second = await open(HOME_PAGE);
    await second.request.fail(new Error('No network.'));
    expect(second.requestRecord).toMatchObject({ state: 'Failure' });
    expect(first.requestRecord).toMatchObject({ state: 'Pending' });
    expect(show(first.page)).toEqual({ pets: pending });
    await first.request.answer({ pets: [makayla] });
    expect(show(first.page)).toEqual(names(makayla));
    expect(show(second.page)).toEqual(names(makayla));
  });

  test('a missing field stays pending after the failed call and the cleanup of its retry', async () => {
    const { open } = await createApp();
    const first = await open(HOME_PAGE);
    await first.request.fail(new Error('No network.'));
    const second = await open(HOME_PAGE);
    second.dispose();
    await second.request.answer({ pets: [makayla] });
    expect(show(first.page)).toEqual({ pets: pending });
  });

  test('two calls of a nested fn send two requests, and the cleanup of one leaves the other', async () => {
    const { open, requests } = await createApp();
    const { page, request } = await open(PET_PAGE, '1');
    await request.answer({ pet: makayla });
    const loadAge = loadAgeOf(page);
    const [, disposeFirst] = loadAge();
    const [age] = loadAge();
    expect(requests).toHaveLength(3);

    disposeFirst();
    const node = { __typename: 'Pet', ...makayla };
    await requests[1]!.answer({ node });
    expect(show(age)).toEqual(pending);
    await requests[2]!.answer({ node });
    expect(show(age)).toEqual(ok(some(11)));
  });

  test('the cleanup of a page also cleans up the calls of its nested fn', async () => {
    const { open, requests } = await createApp();
    const { page, dispose, request } = await open(PET_PAGE, '1');
    await request.answer({ pet: makayla });
    const loadAge = loadAgeOf(page);
    const [age] = loadAge();
    dispose();
    await requests[1]!.answer({ node: { __typename: 'Pet', ...makayla } });
    expect(show(age)).toEqual(pending);
    expect(loadAge).toThrow('after the values');
  });
});
