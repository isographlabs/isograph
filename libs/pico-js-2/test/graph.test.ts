import { beforeEach, describe, expect, test, vi } from 'vitest';
import type * as Pico from '../src/index';

// A test that makes Pico throw leaves its module state unusable, so each test
// gets its own copy of the module.
let pico: typeof Pico;

beforeEach(async () => {
  vi.resetModules();
  pico = await import('../src/index');
  pico.scheduler.schedule = () => {};
});

describe('derived nodes', () => {
  test('a computation receives the values of its reads and its previous value', () => {
    const first = pico.createSourceNode('a');
    const second = pico.createSourceNode(1);
    const compute = vi.fn(
      ([letter, count]: readonly [string, number], _previous?: string) =>
        letter.repeat(count),
    );
    const node = pico.createDerivedNode([first, second], compute);
    expect(pico.readDerivedNode(node)).toBe('a');
    pico.writeSource(second, 2);
    expect(pico.readDerivedNode(node)).toBe('aa');
    expect(compute.mock.calls).toEqual([
      [['a', 1], undefined],
      [['a', 2], undefined],
    ]);
  });

  test('a retained node keeps its value, and its computation receives it', () => {
    const source = pico.createSourceNode(1);
    const node = pico.createDerivedNode(
      [source],
      ([value], previous: ReadonlyArray<number> | undefined) => [
        ...(previous ?? []),
        value,
      ],
    );
    pico.retainDerivedNode(node);
    pico.writeSource(source, 2);
    expect(pico.readDerivedNode(node)).toEqual([1, 2]);
  });

  test('a node without a callback does not run until something reads it', () => {
    const source = pico.createSourceNode(1);
    const compute = vi.fn(([value]: readonly [number]) => value);
    pico.retainDerivedNode(pico.createDerivedNode([source], compute));
    pico.writeSource(source, 2);
    expect(compute).toHaveBeenCalledTimes(1);
  });

  test('a node above an unchanged lazy node does not run', () => {
    const source = pico.createSourceNode(1);
    const parity = pico.createDerivedNode([source], ([value]) => value % 2);
    const compute = vi.fn(([value]: readonly [number]) => value);
    const above = pico.createDerivedNode([parity], compute);
    pico.retainDerivedNode(above);
    pico.writeSource(source, 3);
    expect(pico.readDerivedNode(above)).toBe(1);
    expect(compute).toHaveBeenCalledTimes(1);
  });
});

describe('callbacks', () => {
  test('a callback runs once for each update that changed the value', () => {
    const left = pico.createSourceNode(1);
    const right = pico.createSourceNode(2);
    const sum = pico.createDerivedNode([left, right], ([a, b]) => a + b);
    const onChange = vi.fn();
    pico.retainDerivedNode(sum, onChange);

    pico.startWriteBatch();
    pico.writeSource(left, 2);
    pico.writeSource(right, 1);
    pico.endWriteBatch();
    expect(onChange).not.toHaveBeenCalled();

    pico.writeSource(left, 5);
    expect(onChange.mock.calls).toEqual([[6]]);
  });

  test('a node with inputs at different heights runs once', () => {
    const source = pico.createSourceNode(1);
    const low = pico.createDerivedNode([source], ([value]) => value + 1);
    const high = pico.createDerivedNode([low], ([value]) => value + 1);
    const compute = vi.fn(
      ([a, b, c]: readonly [number, number, number]) => a + b + c,
    );
    const onChange = vi.fn();
    pico.retainDerivedNode(
      pico.createDerivedNode([source, high, low], compute),
      onChange,
    );
    pico.writeSource(source, 10);
    expect(compute).toHaveBeenCalledTimes(2);
    expect(onChange.mock.calls).toEqual([[33]]);
  });

  test('a released callback does not run', () => {
    const source = pico.createSourceNode(1);
    const node = pico.createDerivedNode([source], ([value]) => value);
    const onChange = vi.fn();
    pico.releaseRetain(pico.retainDerivedNode(node, onChange));
    pico.writeSource(source, 2);
    expect(onChange).not.toHaveBeenCalled();
    expect(pico.readDerivedNode(node)).toBe(2);
  });

  test('a callback reads a lazy node above the node that changed', () => {
    const source = pico.createSourceNode(1);
    const node = pico.createDerivedNode([source], ([value]) => value);
    const lazy = pico.createDerivedNode([node], ([value]) => value * 10);
    pico.retainDerivedNode(lazy);
    const seen: Array<number> = [];
    pico.retainDerivedNode(node, () => seen.push(pico.readDerivedNode(lazy)));
    pico.writeSource(source, 2);
    expect(seen).toEqual([20]);
  });
});

describe('joins', () => {
  test('a selection set reuses the object of a nested selection set', () => {
    const alice = {
      name: pico.createSourceNode('Alice'),
      email: pico.createSourceNode('alice@example.com'),
    };
    const bob: typeof alice = {
      name: pico.createSourceNode('Bob'),
      email: pico.createSourceNode('bob@example.com'),
    };
    const foo = pico.createSourceNode('foo');
    const currentUser = pico.createSourceNode(alice);

    const computeUser = vi.fn(([name, email]: readonly [string, string]) => ({
      name,
      email,
    }));
    const userNodes = new Map(
      [alice, bob].map((user) => [
        user,
        pico.createDerivedNode([user.name, user.email], computeUser),
      ]),
    );
    const query = pico.createDerivedNode(
      [
        pico.createJoinNode(
          pico.createDerivedNode(
            [currentUser],
            ([user]) => userNodes.get(user)!,
          ),
        ),
        foo,
      ],
      ([user, foo]) => ({ currentUser: user, foo }),
    );
    const onChange = vi.fn();
    pico.retainDerivedNode(query, onChange);
    const first = pico.readDerivedNode(query);
    expect(first).toEqual({
      currentUser: { name: 'Alice', email: 'alice@example.com' },
      foo: 'foo',
    });

    pico.writeSource(foo, 'bar');
    const second = pico.readDerivedNode(query);
    expect(second.foo).toBe('bar');
    expect(second.currentUser).toBe(first.currentUser);
    expect(computeUser).toHaveBeenCalledTimes(1);

    pico.writeSource(currentUser, bob);
    expect(pico.readDerivedNode(query).currentUser).toBe(
      pico.readDerivedNode(userNodes.get(bob)!),
    );
    expect(onChange).toHaveBeenCalledTimes(2);
  });

  test('a write to a target that the join left does not reach the join', () => {
    const left = pico.createSourceNode('left');
    const right = pico.createSourceNode('right');
    const link = pico.createSourceNode(left);
    const join = pico.createJoinNode(link);
    const onChange = vi.fn();
    pico.retainDerivedNode(join, onChange);
    pico.writeSource(link, right);
    pico.writeSource(left, 'left 2');
    expect(onChange.mock.calls).toEqual([['right']]);
  });

  test('a target that is left in a batch does not run on a removed record', () => {
    const record = pico.createSourceNode<{ name: string } | null>({
      name: 'Alice',
    });
    const user = pico.createDerivedNode([record], ([value]) => value!.name);
    const nobody = pico.createSourceNode(null);
    const currentUser =
      pico.createSourceNode<Pico.GraphNode<string | null>>(user);
    const onChange = vi.fn();
    pico.retainDerivedNode(pico.createJoinNode(currentUser), onChange);
    pico.startWriteBatch();
    pico.writeSource(record, null);
    pico.writeSource(currentUser, nobody);
    pico.endWriteBatch();
    expect(onChange.mock.calls).toEqual([[null]]);
  });

  test('a node does not run with captured values that a batch replaced', () => {
    const items = pico.createSourceNode(['a', 'b']);
    const index = pico.createSourceNode(0);
    const compute = vi.fn(
      (items: ReadonlyArray<string>, index: number) => items[index],
    );
    const item = pico.createJoinNode(
      pico.createDerivedNode([items], ([items]) =>
        pico.createDerivedNode([index], ([index]) => compute(items, index)),
      ),
    );
    pico.retainDerivedNode(item, () => {});
    pico.startWriteBatch();
    pico.writeSource(items, ['x', 'y', 'z']);
    pico.writeSource(index, 2);
    pico.endWriteBatch();
    expect(compute.mock.calls).toEqual([
      [['a', 'b'], 0],
      [['x', 'y', 'z'], 2],
    ]);
  });

  test('a list follows the nodes that its link holds', () => {
    const a = pico.createSourceNode('a');
    const b = pico.createSourceNode('b');
    const friends = pico.createSourceNode<ReadonlyArray<typeof a>>([a]);
    const names = pico.createJoinNode(
      pico.createDerivedNode([friends], ([nodes]) =>
        pico.createDerivedNode(nodes, (values) => values),
      ),
    );
    pico.retainDerivedNode(names, () => {});
    pico.writeSource(friends, [b, a]);
    pico.writeSource(b, 'b 2');
    expect(pico.readDerivedNode(names)).toEqual(['b 2', 'a']);
  });

  test('two joins swap which of them reads the other', () => {
    const forward = pico.createSourceNode(true);
    const leaf = pico.createDerivedNode([], () => 1);
    const first: Pico.DerivedNode<number> = pico.createJoinNode(
      pico.createDerivedNode([forward], ([value]) => (value ? leaf : second)),
    );
    const second: Pico.DerivedNode<number> = pico.createJoinNode(
      pico.createDerivedNode([forward], ([value]) => (value ? first : leaf)),
    );
    pico.retainDerivedNode(first, () => {});
    pico.retainDerivedNode(second, () => {});
    pico.writeSource(forward, false);
    expect(pico.readDerivedNode(first)).toBe(1);
    pico.writeSource(forward, true);
    expect(pico.readDerivedNode(second)).toBe(1);
  });

  test('a join that moves to a higher target in an update waits for the target', () => {
    const source = pico.createSourceNode(0);
    let high = pico.createDerivedNode([source], ([value]) => value);
    for (let depth = 0; depth < 5; depth += 1) {
      const below = high;
      high = pico.createDerivedNode([below], ([value]) => value + 1);
    }
    pico.retainDerivedNode(high, () => {});
    const low = pico.createDerivedNode([source], ([value]) => value);
    const link = pico.createSourceNode(low);
    const compute = vi.fn(([value]: readonly [number]) => value);
    const onChange = vi.fn();
    pico.retainDerivedNode(
      pico.createDerivedNode([pico.createJoinNode(link)], compute),
      onChange,
    );
    pico.startWriteBatch();
    pico.writeSource(source, 10);
    pico.writeSource(link, high);
    pico.endWriteBatch();
    expect(onChange.mock.calls).toEqual([[15]]);
    expect(compute.mock.calls.at(-1)).toEqual([[15], 0]);
    pico.writeSource(source, 20);
    expect(onChange.mock.calls).toEqual([[15], [25]]);
  });

  test('a join that depends on itself throws', () => {
    const leaf = pico.createDerivedNode([], () => 1);
    const link = pico.createSourceNode(leaf);
    const join = pico.createJoinNode(link);
    const above = pico.createDerivedNode([join], ([value]) => value + 1);
    pico.retainDerivedNode(above, () => {});
    expect(() => pico.writeSource(link, above)).toThrow(
      'A join depends on itself.',
    );
  });
});

describe('cleanup', () => {
  test('disposeAll frees a node that nothing needs, and what it read', () => {
    const source = pico.createSourceNode(1);
    const compute = vi.fn(([value]: readonly [number]) => value);
    const below = pico.createDerivedNode([source], compute);
    const above = pico.createDerivedNode([below], ([value]) => value);
    pico.readDerivedNode(above);
    pico.readDerivedNode(below);
    expect(compute).toHaveBeenCalledTimes(1);
    pico.disposeAll();
    pico.readDerivedNode(below);
    expect(compute).toHaveBeenCalledTimes(2);
  });

  test('disposeAll keeps what a retained node reads', () => {
    const source = pico.createSourceNode(1);
    const compute = vi.fn(([value]: readonly [number]) => value);
    const below = pico.createDerivedNode([source], compute);
    pico.retainDerivedNode(pico.createDerivedNode([below], ([value]) => value));
    pico.disposeAll();
    pico.readDerivedNode(below);
    expect(compute).toHaveBeenCalledTimes(1);
  });

  test('the scheduler is called when a node starts to wait for cleanup', () => {
    pico.scheduler.schedule = vi.fn(pico.disposeAll);
    const node = pico.createDerivedNode([], () => 1);
    const retain = pico.retainDerivedNode(node);
    expect(pico.scheduler.schedule).not.toHaveBeenCalled();
    pico.releaseRetain(retain);
    expect(pico.scheduler.schedule).toHaveBeenCalledTimes(1);
  });

  test('a node that was freed and that nothing holds is garbage collected', async () => {
    const source = pico.createSourceNode(1);
    const read = () => {
      const node = pico.createDerivedNode([source], ([value]) => value);
      pico.readDerivedNode(node);
      return new WeakRef(node);
    };
    const reference = read();
    pico.disposeAll();
    await new Promise((resolve) => setTimeout(resolve, 0));
    global.gc!();
    expect(reference.deref()).toBeUndefined();
  });
});

describe('misuse throws', () => {
  test('a computation that reads a node which it did not declare', () => {
    const source = pico.createSourceNode(1);
    const hidden = pico.createDerivedNode([source], ([value]) => value);
    const node = pico.createDerivedNode([], () => pico.readDerivedNode(hidden));
    expect(() => pico.readDerivedNode(node)).toThrow(
      'Pico was called from a computation',
    );
  });

  test('a write in a callback', () => {
    const source = pico.createSourceNode(1);
    const node = pico.createDerivedNode([source], ([value]) => value);
    pico.retainDerivedNode(node, () => pico.writeSource(source, 3));
    expect(() => pico.writeSource(source, 2)).toThrow(
      'An onChange callback can only read',
    );
  });

  test('a read in a write batch', () => {
    const node = pico.createDerivedNode([], () => 1);
    pico.startWriteBatch();
    expect(() => pico.readDerivedNode(node)).toThrow('in a write batch');
  });

  test('a second release of a retain', () => {
    const retain = pico.retainDerivedNode(pico.createDerivedNode([], () => 1));
    pico.releaseRetain(retain);
    expect(() => pico.releaseRetain(retain)).toThrow('already released');
  });
});
