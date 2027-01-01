import { expect, test, vi } from 'vitest';
import {
  type Cell,
  createCell,
  type ReadonlyCell,
  removeLayers,
  returnData,
  type SelectionName,
} from '../src/index';

type Block = Parameters<typeof removeLayers>[0];
type Selection = Block['selections'][number];
type Layers = Selection['layers'];

const select = (alias: string, layers: Layers): Selection => ({
  alias: alias as SelectionName,
  layers,
});

const removed = (
  block: number,
  index: number,
  payload: Layers = null,
): Layers => ({ kind: 'Removed', block, index, payload });

const valueOf = (
  block: Block,
  data: { readonly [alias: string]: unknown },
): unknown => removeLayers<unknown>(block, returnData)({ data });

const pending = { kind: 'Async.Pending', value: null };
const ready = (value: unknown) => ({ kind: 'Async.Ready', value });
const ok = (value: unknown) => ({ kind: 'Result.Ok', value });
const err = { kind: 'Result.Err', value: null };
const some = (value: unknown) => ({ kind: 'Option.Some', value });

test('a removed layer decides the variant of the block, and a layer that stays does not', () => {
  // Cell* Async(*await) Result* { *await nicknames, *_ favoritePhrase }
  const petDetailsBlock: Block = {
    typesInFront: ['Cell', 'Async.Ready', 'Result.Ok'],
    selections: [
      select(
        'favoritePhrase',
        removed(0, 0, {
          kind: 'Variants',
          arms: [{ kind: 'Async.Ready', payload: removed(0, 2) }],
        }),
      ),
      select('nicknames', removed(0, 0, removed(0, 1, removed(0, 2)))),
    ],
  };
  const favoritePhrase = createCell<unknown>(pending);
  const nicknames = createCell<unknown>(pending);
  const data = valueOf(petDetailsBlock, {
    favoritePhrase,
    nicknames,
  }) as ReadonlyCell<unknown>;
  const onChange = vi.fn();

  const [initial] = data.subscribe(onChange);
  expect(initial).toEqual(pending);

  nicknames.set(ready(ok(['Princess'])));
  expect(onChange).toHaveBeenLastCalledWith(
    ready(ok({ favoritePhrase: pending, nicknames: ['Princess'] })),
  );

  favoritePhrase.set(ready(ok(some("Don't bother me!"))));
  expect(onChange).toHaveBeenLastCalledWith(
    ready(
      ok({
        favoritePhrase: ready(some("Don't bother me!")),
        nicknames: ['Princess'],
      }),
    ),
  );

  favoritePhrase.set(ready(err));
  expect(onChange).toHaveBeenLastCalledWith(ready(err));
});

test('the first type in front is decided first', () => {
  const data = { name: pending, age: ready(err) };
  const asyncThenResult = removed(0, 0, removed(0, 1));
  const resultThenAsync = removed(0, 1, removed(0, 0));
  expect(
    valueOf(
      {
        typesInFront: ['Async.Ready', 'Result.Ok'],
        selections: [
          select('name', asyncThenResult),
          select('age', asyncThenResult),
        ],
      },
      data,
    ),
  ).toEqual(pending);
  expect(
    valueOf(
      {
        typesInFront: ['Result.Ok', 'Async.Ready'],
        selections: [
          select('name', resultThenAsync),
          select('age', resultThenAsync),
        ],
      },
      data,
    ),
  ).toEqual(err);
});

test('a removed layer of the other variant is the block, with its payload', () => {
  const denied = { kind: 'Access.Denied', value: 'Ask the vet.' };
  expect(
    valueOf(
      {
        typesInFront: ['Access.Granted'],
        selections: [select('chart', removed(0, 0)), select('name', null)],
      },
      { chart: denied, name: 'Makayla' },
    ),
  ).toEqual(denied);
});

test('a type in front that removes nothing gives its layer', () => {
  expect(
    valueOf(
      { typesInFront: ['Option.Some'], selections: [select('name', null)] },
      { name: 'Mimi' },
    ),
  ).toEqual(some({ name: 'Mimi' }));
});

const petBlock: Block = {
  typesInFront: ['Cell'],
  selections: [
    select(
      'pet',
      removed(0, 0, {
        kind: 'Object',
        selections: [select('name', removed(0, 0))],
      }),
    ),
  ],
};

test('a cell inside the value of a removed cell is removed', () => {
  const name = createCell('Kiki');
  const data = valueOf(petBlock, {
    pet: createCell({ name }),
  }) as ReadonlyCell<unknown>;
  const onChange = vi.fn();

  const [initial] = data.subscribe(onChange);
  expect(initial).toEqual({ pet: { name: 'Kiki' } });

  name.set('Rezor');
  expect(onChange.mock.calls).toEqual([[{ pet: { name: 'Rezor' } }]]);
});

test('the cleanup of the cell of a block ends every subscription', () => {
  let subscriptions = 0;
  const countedCell = <T>(value: T): Cell<T> => {
    const cell = createCell(value);
    return {
      ...cell,
      subscribe: (onChange) => {
        subscriptions++;
        const [current, cleanup] = cell.subscribe(onChange);
        return [
          current,
          () => {
            subscriptions--;
            cleanup();
          },
        ];
      },
    };
  };
  const pet = countedCell({ name: countedCell('Kiki') });
  const data = valueOf(petBlock, { pet }) as ReadonlyCell<unknown>;

  const [, cleanup] = data.subscribe(() => {});
  pet.set({ name: countedCell('Rezor') });
  expect(subscriptions).toBe(2);

  cleanup();
  expect(subscriptions).toBe(0);
});

test('the value of an inactive `when` stays null', () => {
  expect(
    valueOf(
      {
        typesInFront: ['Async.Ready'],
        selections: [
          select('Boarding', {
            kind: 'Object',
            selections: [select('number', removed(0, 0))],
          }),
        ],
      },
      { Boarding: null },
    ),
  ).toEqual(ready({ Boarding: null }));
});

test('the function of the field gets the other keys of the input', () => {
  const input = { data: {}, parameters: { size: 1 } };
  expect(
    removeLayers(
      { typesInFront: ['Option.Some'], selections: [] },
      (received: unknown) => received,
    )(input),
  ).toEqual({ data: some({}), parameters: { size: 1 } });
});

test('a layer inside an inner block that the outer block removes is a layer of the outer block', () => {
  // Cell* Async(*await) { later: Result* { *await age } }
  const block: Block = {
    typesInFront: ['Cell', 'Async.Ready'],
    selections: [
      select('later', {
        kind: 'Block',
        block: {
          typesInFront: ['Result.Ok'],
          selections: [
            select('age', removed(1, 0, removed(1, 1, removed(0, 0)))),
          ],
        },
      }),
    ],
  };
  const age = createCell<unknown>(pending);
  const data = valueOf(block, { later: { age } }) as ReadonlyCell<unknown>;
  expect(data.getUnsafe()).toEqual(pending);

  age.set(ready(err));
  expect(data.getUnsafe()).toEqual(ready({ later: err }));
});
