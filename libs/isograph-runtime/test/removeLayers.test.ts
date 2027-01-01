import { expect, test, vi } from 'vitest';
import {
  type Cell,
  cellFunctions,
  createCell,
  enumFunctions,
  type ReadonlyCell,
  removeLayers,
  returnData,
  type SelectionName,
} from '../src/index';

type Layers = Parameters<typeof removeLayers>[0];
type Kind<K> = Extract<Layers, { readonly kind: K }>;
type Selection = Kind<'Object'>['selections'][number];

const select = (alias: string, layers: Layers): Selection => ({
  alias: alias as SelectionName,
  layers,
});

const object = (selections: Kind<'Object'>['selections']): Layers => ({
  kind: 'Object',
  selections,
});

const unwrapped = (
  unwraps: Kind<'Unwrapped'>['unwraps'],
  payload: Layers,
): Layers => ({ kind: 'Unwrapped', unwraps, payload });

const removed = (
  unwrapped: number,
  index: number,
  payload: Layers = null,
): Layers => ({ kind: 'Removed', unwrapped, index, payload });

const valueOf = (
  layers: Layers,
  data: { readonly [alias: string]: unknown },
): unknown => removeLayers<unknown>(layers, returnData)({ data });

const pending = { kind: 'Async.Pending', value: null };
const ready = (value: unknown) => ({ kind: 'Async.Ready', value });
const ok = (value: unknown) => ({ kind: 'Result.Ok', value });
const err = { kind: 'Result.Err', value: null };
const some = (value: unknown) => ({ kind: 'Option.Some', value });

test('a removed layer decides the variant of the value, and a layer that stays does not', () => {
  // Cell* Async(*await) Result* { *await nicknames, *_ favoritePhrase }
  const petDetailsLayers = unwrapped(
    [cellFunctions, enumFunctions('Async.Ready'), enumFunctions('Result.Ok')],
    object([
      select(
        'favoritePhrase',
        removed(0, 0, {
          kind: 'Variants',
          arms: [{ kind: 'Async.Ready', payload: removed(0, 2) }],
        }),
      ),
      select('nicknames', removed(0, 0, removed(0, 1, removed(0, 2)))),
    ]),
  );
  const favoritePhrase = createCell<unknown>(pending);
  const nicknames = createCell<unknown>(pending);
  const data = valueOf(petDetailsLayers, {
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

test('the first unwrap is decided first', () => {
  const data = { name: pending, age: ready(err) };
  const asyncThenResult = removed(0, 0, removed(0, 1));
  const resultThenAsync = removed(0, 1, removed(0, 0));
  expect(
    valueOf(
      unwrapped(
        [enumFunctions('Async.Ready'), enumFunctions('Result.Ok')],
        object([
          select('name', asyncThenResult),
          select('age', asyncThenResult),
        ]),
      ),
      data,
    ),
  ).toEqual(pending);
  expect(
    valueOf(
      unwrapped(
        [enumFunctions('Result.Ok'), enumFunctions('Async.Ready')],
        object([
          select('name', resultThenAsync),
          select('age', resultThenAsync),
        ]),
      ),
      data,
    ),
  ).toEqual(err);
});

test('a removed layer of the other variant is the value, with its payload', () => {
  const denied = { kind: 'Access.Denied', value: 'Ask the vet.' };
  expect(
    valueOf(
      unwrapped(
        [enumFunctions('Access.Granted')],
        object([select('chart', removed(0, 0)), select('name', null)]),
      ),
      { chart: denied, name: 'Makayla' },
    ),
  ).toEqual(denied);
});

test('an unwrap that removes nothing gives its layer', () => {
  expect(
    valueOf(unwrapped([enumFunctions('Option.Some')], null), { name: 'Mimi' }),
  ).toEqual(some({ name: 'Mimi' }));
});

const petLayers = unwrapped(
  [cellFunctions],
  object([
    select('pet', removed(0, 0, object([select('name', removed(0, 0))]))),
  ]),
);

test('a cell inside the value of a removed cell is removed', () => {
  const name = createCell('Kiki');
  const data = valueOf(petLayers, {
    pet: createCell({ name }),
  }) as ReadonlyCell<unknown>;
  const onChange = vi.fn();

  const [initial] = data.subscribe(onChange);
  expect(initial).toEqual({ pet: { name: 'Kiki' } });

  name.set('Rezor');
  expect(onChange.mock.calls).toEqual([[{ pet: { name: 'Rezor' } }]]);
});

test('the cleanup of the cell of a selection set ends every subscription', () => {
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
  const data = valueOf(petLayers, { pet }) as ReadonlyCell<unknown>;

  const [, cleanup] = data.subscribe(() => {});
  pet.set({ name: countedCell('Rezor') });
  expect(subscriptions).toBe(2);

  cleanup();
  expect(subscriptions).toBe(0);
});

test('the value of an inactive `when` is null inside the layers of the unwraps', () => {
  const layers = object([select('number', removed(0, 0))]);
  const data = { Boarding: null };
  expect(
    valueOf(
      unwrapped(
        [enumFunctions('Async.Ready')],
        object([select('Boarding', layers)]),
      ),
      data,
    ),
  ).toEqual(ready({ Boarding: null }));
  expect(
    valueOf(
      object([
        select('Boarding', unwrapped([enumFunctions('Async.Ready')], layers)),
      ]),
      data,
    ),
  ).toEqual({ Boarding: ready(null) });
});

test('the unwraps before a field put their layers around its value', () => {
  // Cell* Async* age
  const layers = removed(0, 0, removed(0, 1));
  const age = createCell<unknown>(pending);
  const data = valueOf(
    object([
      select(
        'age',
        unwrapped([cellFunctions, enumFunctions('Async.Ready')], layers),
      ),
    ]),
    { age },
  ) as { readonly age: ReadonlyCell<unknown> };
  expect(data.age.getUnsafe()).toEqual(pending);

  age.set(ready(3));
  expect(data.age.getUnsafe()).toEqual(ready(3));
});

const asyncFunctions = enumFunctions('Async.Ready', 'Async.Pending');
type PendingValue = { readonly value: Promise<null> };

test('the promise of an unwrap resolves when a cell that another unwrap removes changes', async () => {
  // Cell* Async* { pet { name } }
  const layers = unwrapped(
    [cellFunctions, asyncFunctions],
    object([
      select('pet', removed(0, 0, object([select('name', removed(0, 1))]))),
    ]),
  );
  const unanswered = { kind: 'Async.Pending', value: new Promise(() => {}) };
  const pet = createCell<unknown>({ name: unanswered });
  const data = valueOf(layers, { pet }) as ReadonlyCell<PendingValue>;

  const { value: promise } = data.getUnsafe();
  pet.set({ name: ready('Mimi') });
  await promise;
  expect(data.getUnsafe()).toEqual(ready({ pet: { name: 'Mimi' } }));
});

test('the promise of an unwrap inside the braces of `Cell*` resolves when the cell changes', async () => {
  // Cell* { later: Async* { name } }
  const later = unwrapped(
    [asyncFunctions],
    object([select('name', removed(0, 0, removed(1, 0)))]),
  );
  const unanswered = { kind: 'Async.Pending', value: new Promise(() => {}) };
  const name = createCell<unknown>(unanswered);
  const data = valueOf(
    unwrapped([cellFunctions], object([select('later', later)])),
    { later: { name } },
  ) as ReadonlyCell<{ readonly later: PendingValue }>;

  const { value: promise } = data.getUnsafe().later;
  name.set(ready('Mimi'));
  await promise;
  expect(data.getUnsafe()).toEqual({ later: ready({ name: 'Mimi' }) });
});

test('the function of the field gets the other keys of the input', () => {
  const input = { data: {}, parameters: { size: 1 } };
  expect(
    removeLayers(
      unwrapped([enumFunctions('Option.Some')], null),
      (received: unknown) => received,
    )(input),
  ).toEqual({ data: some({}), parameters: { size: 1 } });
});

test('a layer inside an inner selection set that an outer unwrap removes is a layer of the outer value', () => {
  // Cell* Async(*await) { later: Result* { *await age } }
  const age_ = removed(0, 0, removed(0, 1, removed(1, 0)));
  const later = unwrapped(
    [enumFunctions('Result.Ok')],
    object([select('age', age_)]),
  );
  const layers = unwrapped(
    [cellFunctions, enumFunctions('Async.Ready')],
    object([select('later', later)]),
  );
  const age = createCell<unknown>(pending);
  const data = valueOf(layers, {
    later: { age },
  }) as ReadonlyCell<unknown>;
  expect(data.getUnsafe()).toEqual(pending);

  age.set(ready(err));
  expect(data.getUnsafe()).toEqual(ready({ later: err }));
});

// Cell* Async* { pets { name } }
const petNames = unwrapped(
  [cellFunctions, enumFunctions('Async.Ready')],
  object([
    select('pets', {
      kind: 'List',
      payload: object([select('name', removed(0, 0, removed(0, 1)))]),
    }),
  ]),
);

test('a layer that is unwrapped in each item of a list is one layer of the value', () => {
  const first = createCell<unknown>(pending);
  const second = createCell<unknown>(pending);
  const data = valueOf(petNames, {
    pets: [{ name: first }, { name: second }],
  }) as ReadonlyCell<unknown>;
  const onChange = vi.fn();
  data.subscribe(onChange);

  first.set(ready('Mimi'));
  expect(onChange).toHaveBeenLastCalledWith(pending);

  second.set(ready('Kiki'));
  expect(onChange).toHaveBeenLastCalledWith(
    ready({ pets: [{ name: 'Mimi' }, { name: 'Kiki' }] }),
  );
});

test('the value of an empty list is ready', () => {
  const data = valueOf(petNames, { pets: [] }) as ReadonlyCell<unknown>;
  expect(data.getUnsafe()).toEqual(ready({ pets: [] }));
});
