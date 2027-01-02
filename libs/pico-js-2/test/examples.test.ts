import { beforeEach, describe, expect, test, vi } from 'vitest';
import type * as Pico from '../src/index';
import type { DerivedNode, SourceNode } from '../src/index';
import { countReachable } from './garbage';

// A cycle makes Pico throw, and its module state is unusable afterwards.
let pico: typeof Pico;

beforeEach(async () => {
  vi.resetModules();
  pico = await import('../src/index');
  pico.scheduler.schedule = () => {};
});

type Person = {
  readonly name: SourceNode<string>;
  readonly parent: SourceNode<Person | null>;
};

function createPerson(name: string, parent: Person | null): Person {
  return {
    name: pico.createSourceNode(name),
    parent: pico.createSourceNode<Person | null>(parent),
  };
}

/** The node of each person, created when something asks for it. */
function nodePerPerson<TValue>(
  create: (person: Person) => DerivedNode<TValue>,
): (person: Person) => DerivedNode<TValue> {
  const nodes = new Map<Person, DerivedNode<TValue>>();
  return (person) => {
    const node = nodes.get(person) ?? create(person);
    nodes.set(person, node);
    return node;
  };
}

function createRootName(): (person: Person) => DerivedNode<string> {
  const ownName = nodePerPerson((person) =>
    pico.createDerivedNode([person.name], ([name]) => name),
  );
  const rootName: (person: Person) => DerivedNode<string> = nodePerPerson(
    (person) =>
      pico.createJoinNode(
        pico.createDerivedNode([person.parent], ([parent]) =>
          parent == null ? ownName(person) : rootName(parent),
        ),
      ),
  );
  return rootName;
}

describe('one of two nodes', () => {
  test('a computation that lists both runs for the unused one, and nothing above it runs', () => {
    const condition = pico.createSourceNode(true);
    const used = pico.createSourceNode('used');
    const unused = pico.createSourceNode('unused');
    const choose = vi.fn(([first, a, b]: readonly [boolean, string, string]) =>
      first ? a : b,
    );
    const shout = vi.fn(([text]: readonly [string]) => text.toUpperCase());
    const onChange = vi.fn();
    pico.retainDerivedNode(
      pico.createDerivedNode(
        [pico.createDerivedNode([condition, used, unused], choose)],
        shout,
      ),
      onChange,
    );

    pico.writeSource(unused, 'other');
    expect(choose).toHaveBeenCalledTimes(2);
    expect(shout).toHaveBeenCalledTimes(1);

    pico.writeSource(condition, false);
    expect(onChange.mock.calls).toEqual([['OTHER']]);
  });

  test('a join that selects one is not reached by the other', () => {
    const condition = pico.createSourceNode(true);
    const used = pico.createSourceNode('used');
    const unused = pico.createSourceNode('unused');
    const select = vi.fn(([first]: readonly [boolean]) =>
      first ? used : unused,
    );
    const shout = vi.fn(([text]: readonly [string]) => text.toUpperCase());
    const onChange = vi.fn();
    pico.retainDerivedNode(
      pico.createDerivedNode(
        [pico.createJoinNode(pico.createDerivedNode([condition], select))],
        shout,
      ),
      onChange,
    );

    pico.writeSource(unused, 'other');
    expect(select).toHaveBeenCalledTimes(1);
    expect(shout).toHaveBeenCalledTimes(1);

    pico.writeSource(condition, false);
    expect(onChange.mock.calls).toEqual([['OTHER']]);
  });
});

test('a link to a record with an equal name runs nothing above the join', () => {
  const bob = createPerson('Bob', null);
  const otherBob = createPerson('Bob', null);
  const alice = createPerson('Alice', bob);
  const greet = vi.fn(([name]: readonly [string]) => `Hello, ${name}`);
  const onChange = vi.fn();
  pico.retainDerivedNode(
    pico.createDerivedNode(
      [
        pico.createJoinNode(
          pico.createDerivedNode(
            [alice.parent],
            ([parent]) => (parent ?? alice).name,
          ),
        ),
      ],
      greet,
    ),
    onChange,
  );

  pico.writeSource(alice.parent, otherBob);
  pico.writeSource(bob.name, 'Robert');
  expect(greet).toHaveBeenCalledTimes(1);

  pico.writeSource(otherBob.name, 'Rob');
  expect(onChange.mock.calls).toEqual([['Hello, Rob']]);
});

describe('the name of the root ancestor', () => {
  test('a change of a link below an unchanged root runs nothing above it', () => {
    const rhea = createPerson('Rhea', null);
    const ari = createPerson('Ari', rhea);
    const bo = createPerson('Bo', ari);
    const banner = vi.fn(([name]: readonly [string]) => `House ${name}`);
    pico.retainDerivedNode(
      pico.createDerivedNode([createRootName()(bo)], banner),
      () => {},
    );
    pico.writeSource(bo.parent, rhea);
    expect(banner).toHaveBeenCalledTimes(1);
  });

  test('a link moves to a deeper chain, which exists or is created on demand', () => {
    const rhea = createPerson('Rhea', null);
    const ari = createPerson('Ari', rhea);
    const bo = createPerson('Bo', ari);
    const yara = Array.from({ length: 6 }).reduce<Person>(
      (parent, _, index) => createPerson(`${index}`, parent),
      createPerson('Zed', null),
    );
    const rootName = createRootName();
    const onChange = vi.fn();
    pico.retainDerivedNode(rootName(bo), onChange);
    pico.retainDerivedNode(rootName(yara), () => {});

    pico.writeSource(ari.parent, yara);
    pico.writeSource(ari.parent, rhea);
    pico.writeSource(ari.parent, createPerson('Wren', yara));
    expect(onChange.mock.calls).toEqual([['Zed'], ['Rhea'], ['Zed']]);
  });

  test('two records swap their places in the chain in one batch', () => {
    const rhea = createPerson('Rhea', null);
    const ari = createPerson('Ari', rhea);
    const bo = createPerson('Bo', ari);
    const rootName = createRootName();
    const onChangeOfAri = vi.fn();
    const onChangeOfBo = vi.fn();
    pico.retainDerivedNode(rootName(ari), onChangeOfAri);
    pico.retainDerivedNode(rootName(bo), onChangeOfBo);

    pico.startWriteBatch();
    pico.writeSource(bo.parent, null);
    pico.writeSource(ari.parent, bo);
    pico.endWriteBatch();
    expect(onChangeOfAri.mock.calls).toEqual([['Bo']]);
    expect(onChangeOfBo.mock.calls).toEqual([['Bo']]);
  });

  test('two records that are the parents of each other are an error', () => {
    const ari = createPerson('Ari', null);
    const bo = createPerson('Bo', ari);
    pico.retainDerivedNode(createRootName()(bo), () => {});
    expect(() => {
      pico.writeSource(ari.parent, bo);
    }).toThrow();
  });
});

test('a node above a join waits for a target that is higher than itself', () => {
  const source = pico.createSourceNode(1);
  const high = Array.from({ length: 5 }).reduce<DerivedNode<number>>(
    (below) => pico.createDerivedNode([below], ([value]) => value),
    pico.createDerivedNode([source], ([value]) => value),
  );
  const link = pico.createSourceNode<DerivedNode<number>>(
    pico.createDerivedNode([], () => 0),
  );
  const above = pico.createDerivedNode(
    [pico.createJoinNode(link)],
    ([value]) => value,
  );
  const compute = vi.fn(
    ([value, target]: readonly [number, number]) => `${value} ${target}`,
  );
  pico.retainDerivedNode(
    pico.createDerivedNode([source, above], compute),
    () => {},
  );
  pico.writeSource(link, high);
  pico.writeSource(source, 2);
  expect(compute.mock.results.map(({ value }) => String(value))).toEqual([
    '1 0',
    '1 1',
    '2 2',
  ]);
});

test('a selection creates a node from the values that it received', () => {
  type Household =
    | { readonly kind: 'HasFriends'; readonly bestFriend: Person }
    | { readonly kind: 'HasPets'; readonly petCount: number };
  const bob = createPerson('Bob', null);
  const household = pico.createSourceNode<Household>({
    kind: 'HasPets',
    petCount: 2,
  });
  const onChange = vi.fn();
  pico.retainDerivedNode(
    pico.createJoinNode(
      pico.createDerivedNode([household], ([value]) =>
        value.kind === 'HasFriends'
          ? pico.createDerivedNode([value.bestFriend.name], ([name]) => name)
          : pico.createDerivedNode([], () => `${value.petCount} pets`),
      ),
    ),
    onChange,
  );

  pico.writeSource(household, { kind: 'HasPets', petCount: 3 });
  pico.writeSource(household, { kind: 'HasFriends', bestFriend: bob });
  pico.writeSource(bob.name, 'Bobby');
  expect(onChange.mock.calls).toEqual([['3 pets'], ['Bob'], ['Bobby']]);
});

test('a change in one nested object keeps the other nested objects', () => {
  type PersonValue = {
    readonly name: string;
    readonly parent: PersonValue | null;
  };
  const rhea = createPerson('Rhea', null);
  const ari = createPerson('Ari', rhea);
  const cy = createPerson('Cy', null);
  const nobody = pico.createDerivedNode([], () => null);
  const personNode: (person: Person) => DerivedNode<PersonValue> =
    nodePerPerson((person) =>
      pico.createDerivedNode(
        [
          person.name,
          pico.createJoinNode<PersonValue | null>(
            pico.createDerivedNode([person.parent], ([parent]) =>
              parent == null ? nobody : personNode(parent),
            ),
          ),
        ],
        ([name, parent]) => ({ name, parent }),
      ),
    );
  const people = pico.createDerivedNode(
    [personNode(ari), personNode(cy)],
    (values) => values,
  );
  pico.retainDerivedNode(people, () => {});
  const [ariBefore, cyBefore] = pico.readDerivedNode(people);

  pico.writeSource(ari.name, 'Aria');
  const [ariAfter, cyAfter] = pico.readDerivedNode(people);
  expect(ariAfter.name).toBe('Aria');
  expect(ariAfter.parent).toBe(ariBefore.parent);
  expect(cyAfter).toBe(cyBefore);
});

test('no node is reachable after every retain is released and the queue is empty', async () => {
  const rhea = createPerson('Rhea', null);
  const ari = createPerson('Ari', rhea);
  const bo = createPerson('Bo', ari);
  const useNodes = (): ReadonlyArray<WeakRef<object>> => {
    const rootName = createRootName();
    const people = [rhea, ari, bo];
    const retains = people.map((person) =>
      pico.retainDerivedNode(rootName(person), () => {}),
    );
    pico.writeSource(bo.parent, rhea);
    retains.forEach((retain) => {
      pico.releaseRetain(retain);
    });
    return people.map((person) => new WeakRef(rootName(person)));
  };
  const derived = useNodes();
  while (pico.disposeNext()) {}
  expect(await countReachable([{ sources: [rhea, ari, bo], derived }])).toBe(0);
});
