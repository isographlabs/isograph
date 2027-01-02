import { expectTypeOf, test } from 'vitest';
import {
  createDerivedNode,
  createJoinNode,
  createSourceNode,
  writeSource,
  type DerivedNode,
  type SourceNode,
} from '../src/index';

test('a computation receives the value type of each read', () => {
  const label = createDerivedNode(
    [createSourceNode('a'), createDerivedNode([], () => 1)],
    ([letter, count]) => {
      expectTypeOf(letter).toEqualTypeOf<string>();
      expectTypeOf(count).toEqualTypeOf<number>();
      return letter.length > count;
    },
  );
  expectTypeOf(label).toEqualTypeOf<DerivedNode<boolean>>();
});

test('a join has the value type of the nodes that its link can hold', () => {
  const link = createSourceNode<SourceNode<string> | DerivedNode<null>>(
    createSourceNode('a'),
  );
  expectTypeOf(createJoinNode(link)).toEqualTypeOf<
    DerivedNode<string | null>
  >();
});

test('the written value has the type of the source', () => {
  const source = createSourceNode({ id: 1, name: 'a' });
  // @ts-expect-error the value has no name
  writeSource(source, { id: 1 });
});
