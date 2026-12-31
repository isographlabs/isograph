import type { ReadonlyCell } from '@isograph/runtime';
import { describe, expect, test, vi } from 'vitest';
import type { GraphQLFetch } from '../src/__isograph/plugins/graphql/fetch';
import {
  createServer,
  createStore,
  loadFn,
  show,
  throws,
  waits,
} from './fixture';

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

const some = (value: unknown) => ({ kind: 'Option.Some', value });

/** What the home page shows for these pets. */
const names = (...pets: ReadonlyArray<Pet>) => ({
  pets: pets.map(({ id, name }) => ({ id, PetCard: { name } })),
});

/** What the page with the ages shows for these pets. */
const ages = (...pets: ReadonlyArray<Pet>) => ({
  pets: pets.map(({ id, age }) => ({ id, age: some(age) })),
});

/** What the page of a pet shows. */
const petPage = ({ name, friend }: Pet) => ({
  pet: {
    Some: {
      PetCard: { name },
      friend: {
        Some: friend == null ? null : { id: friend.id, name: friend.name },
      },
      loadAge: expect.any(Function),
    },
  },
});

/** A store and its requests, which the test answers one by one. */
async function createApp() {
  const { graphqlStore } = await createStore(fixture);
  const requests: Array<{
    /** Answers as a server with this data does. */
    readonly answer: (rootValue: unknown) => Promise<void>;
    /** Answers with this body. */
    readonly answerWith: (body: unknown) => Promise<void>;
    readonly fail: (error: unknown) => Promise<void>;
  }> = [];
  const graphqlFetch: GraphQLFetch = (text, variables) =>
    new Promise((resolve, reject) => {
      const written = () => new Promise<void>((done) => setTimeout(done));
      requests.push({
        answer: (rootValue) => {
          resolve(createServer(fixture, rootValue)(text, variables));
          return written();
        },
        answerWith: (body) => {
          resolve(body);
          return written();
        },
        fail: (error) => {
          reject(error);
          return written();
        },
      });
    });
  return {
    /** Calls a top-level `fn` and returns its page, cleanup and request. */
    open: async (fn: string, ...args: ReadonlyArray<unknown>) => {
      const call = await loadFn(fixture, fn);
      const [page, dispose] = call({ graphqlStore, graphqlFetch }, ...args);
      return { page, dispose, request: requests.at(-1)! };
    },
    requests,
  };
}

/** The nested `fn` of the page of a pet. */
function loadAgeOf(page: unknown) {
  const { pet } = show(page) as {
    readonly pet: {
      readonly Some: {
        readonly loadAge: () => readonly [unknown, () => void];
      };
    };
  };
  return pet.Some.loadAge;
}

describe('the store before the page opens', () => {
  test('a page waits for a link that the store does not have', async () => {
    const { open } = await createApp();
    const home = await open(HOME_PAGE);
    await home.request.answer({ pets: [makayla] });
    const { page, request } = await open(PET_PAGE, '1');
    expect(show(page)).toEqual({ pet: waits });

    await request.answer({ pet: makayla });
    expect(show(page)).toEqual(petPage(makayla));
  });

  test('a page shows the objects that the store has and waits for their other fields', async () => {
    const { open } = await createApp();
    const home = await open(HOME_PAGE);
    await home.request.answer({ pets: [makayla, mimi] });
    const { page, request } = await open(AGE_PAGE);
    expect(show(page)).toEqual({
      pets: [
        { id: '1', age: waits },
        { id: '2', age: waits },
      ],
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
    expect(show(second.page)).toEqual({ pet: waits });

    await second.request.answer({ pet: mimi });
    expect(show(second.page)).toEqual(petPage(mimi));
    expect(show(first.page)).toEqual(petPage(makayla));
  });

  test.each([
    ['longer', [makayla, mimi, henry]],
    ['shorter', [makayla]],
    ['empty', []],
    ['in another order', [mimi, makayla]],
    ['with another object', [makayla, henry]],
    ['with another name', [makayla, { ...mimi, name: 'Kiki' }]],
  ])(
    'a list that is %s in the next response changes on both pages',
    async (_, pets) => {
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
    ['another object', mimi, henry],
    ['no object', mimi, undefined],
    ['an object for the first time', undefined, mimi],
  ])(
    'a link that has %s in the next response changes on both pages',
    async (_, before, after) => {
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
      pets: [
        { id: '3', PetCard: { name: waits } },
        { id: '1', PetCard: { name: 'Makayla' } },
      ],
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
  /** The cell of `pets` on the home page. */
  const petsOf = (page: unknown) =>
    (page as ReadonlyCell<{ readonly pets: ReadonlyCell<unknown> }>).getUnsafe()
      .pets;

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
    expect(show(age)).toEqual(some(7));
  });
});

describe('the response', () => {
  test.each([
    ['only errors', { errors: ['No.'] }, 'Error: The GraphQL request failed.'],
    [
      'errors and data that is null',
      { data: null, errors: ['No.'] },
      'Error: The GraphQL request failed.',
    ],
    [
      'errors and data',
      { data: { pets: [makayla] }, errors: ['No.'] },
      'Error: The GraphQL request failed.',
    ],
  ])('a page throws if the body has %s', async (_, body, error) => {
    const { open } = await createApp();
    const { page, request } = await open(HOME_PAGE);
    await request.answerWith(body);
    expect(show(page)).toEqual({ pets: throws(error) });
  });

  test.each([
    ['is empty', {}],
    ['has data that is null and no errors', { data: null }],
    ['is null', null],
    ['is not an object', 'Bad gateway'],
  ])('a page throws if the body %s', async (_, body) => {
    const { open } = await createApp();
    const { page, request } = await open(HOME_PAGE);
    await request.answerWith(body);
    expect(show(page)).toEqual({
      pets: { text: expect.stringMatching(/^throws TypeError: /) },
    });
  });

  test('a field that can be null and is missing in the body is None', async () => {
    const { open } = await createApp();
    const { page, request } = await open(AGE_PAGE);
    await request.answerWith({ data: { pets: [{ id: '1' }] } });
    expect(show(page)).toEqual({
      pets: [{ id: '1', age: { kind: 'Option.None', value: null } }],
    });
  });

  test('a page throws the error of graphqlFetch', async () => {
    const { open } = await createApp();
    const { page, request } = await open(HOME_PAGE);
    await request.fail(new Error('No network.'));
    expect(show(page)).toEqual({ pets: throws('Error: No network.') });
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

  test('only the fields without a value have the error of a request', async () => {
    const { open } = await createApp();
    const home = await open(HOME_PAGE);
    await home.request.answer({ pets: [makayla] });
    const { page, request } = await open(AGE_PAGE);
    await request.fail(new Error('No network.'));
    expect(show(page)).toEqual({
      pets: [{ id: '1', age: throws('Error: No network.') }],
    });
    expect(show(home.page)).toEqual(names(makayla));
  });

  test('a call after a failure waits again, and its response reaches both pages', async () => {
    const { open } = await createApp();
    const first = await open(HOME_PAGE);
    await first.request.fail(new Error('No network.'));
    const second = await open(HOME_PAGE);
    expect(show(first.page)).toEqual({ pets: waits });
    expect(show(second.page)).toEqual({ pets: waits });

    await second.request.answer({ pets: [makayla] });
    expect(show(first.page)).toEqual(names(makayla));
    expect(show(second.page)).toEqual(names(makayla));
  });

  test('a second failure replaces the error of the first one', async () => {
    const { open } = await createApp();
    const first = await open(HOME_PAGE);
    await first.request.fail(new Error('No network.'));
    const second = await open(HOME_PAGE);
    await second.request.fail(new Error('Still no network.'));
    const error = { pets: throws('Error: Still no network.') };
    expect(show(first.page)).toEqual(error);
    expect(show(second.page)).toEqual(error);
  });

  test('a page shows that an object no longer exists', async () => {
    const { open } = await createApp();
    const home = await open(HOME_PAGE);
    await home.request.answer({ pets: [makayla] });
    const first = await open(PET_PAGE, '1');
    await first.request.answer({ pet: makayla });
    const second = await open(PET_PAGE, '1');
    await second.request.answer({ pet: null });
    expect(show(first.page)).toEqual({ pet: { Some: null } });
    expect(show(second.page)).toEqual({ pet: { Some: null } });
    expect(show(home.page)).toEqual(names(makayla));
  });

  test('a nested fn on an object that no longer exists has an error, and the page keeps its values', async () => {
    const { open, requests } = await createApp();
    const { page, request } = await open(PET_PAGE, '1');
    await request.answer({ pet: makayla });
    const [age] = loadAgeOf(page)();
    await requests[1]!.answer({ node: null });
    expect(show(age)).toEqual(
      throws('Error: The server has no Pet with the ID 1.'),
    );
    expect(show(page)).toEqual(petPage(makayla));
  });
});

describe('time', () => {
  test('a response that arrives after the cleanup is not in the store', async () => {
    const { open } = await createApp();
    const first = await open(HOME_PAGE);
    first.dispose();
    await first.request.answer({ pets: [makayla] });
    const second = await open(HOME_PAGE);
    expect(show(second.page)).toEqual({ pets: waits });

    await second.request.answer({ pets: [mimi] });
    expect(show(second.page)).toEqual(names(mimi));
  });

  test('a failure that arrives after the cleanup does not reach another page', async () => {
    const { open } = await createApp();
    const first = await open(HOME_PAGE);
    const second = await open(HOME_PAGE);
    first.dispose();
    await first.request.fail(new Error('No network.'));
    expect(show(second.page)).toEqual({ pets: waits });
  });

  test('the response of another page can be the first one', async () => {
    const { open } = await createApp();
    const home = await open(HOME_PAGE);
    const other = await open(AGE_PAGE);
    await other.request.answer({ pets: [makayla] });
    expect(show(other.page)).toEqual(ages(makayla));
    expect(show(home.page)).toEqual({
      pets: [{ id: '1', PetCard: { name: waits } }],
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
    expect(show(first.page)).toEqual({ pet: waits });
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
      pets: [
        { id: '1', PetCard: { name: 'Makayla' } },
        { id: '2', PetCard: { name: waits } },
      ],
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

  test('a page throws the error of one request until the response of the other one arrives', async () => {
    const { open } = await createApp();
    const first = await open(HOME_PAGE);
    const second = await open(HOME_PAGE);
    await second.request.fail(new Error('No network.'));
    expect(show(first.page)).toEqual({ pets: throws('Error: No network.') });
    await first.request.answer({ pets: [makayla] });
    expect(show(first.page)).toEqual(names(makayla));
    expect(show(second.page)).toEqual(names(makayla));
  });

  test('a page with an error waits after a second call that is cleaned up before its response', async () => {
    const { open } = await createApp();
    const first = await open(HOME_PAGE);
    await first.request.fail(new Error('No network.'));
    const second = await open(HOME_PAGE);
    second.dispose();
    await second.request.answer({ pets: [makayla] });
    expect(show(first.page)).toEqual({ pets: waits });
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
    expect(show(age)).toEqual(waits);
    await requests[2]!.answer({ node });
    expect(show(age)).toEqual(some(11));
  });

  test('the cleanup of a page also cleans up the calls of its nested fn', async () => {
    const { open, requests } = await createApp();
    const { page, dispose, request } = await open(PET_PAGE, '1');
    await request.answer({ pet: makayla });
    const loadAge = loadAgeOf(page);
    const [age] = loadAge();
    dispose();
    await requests[1]!.answer({ node: { __typename: 'Pet', ...makayla } });
    expect(show(age)).toEqual(waits);
    expect(loadAge).toThrow('after the values');
  });
});
