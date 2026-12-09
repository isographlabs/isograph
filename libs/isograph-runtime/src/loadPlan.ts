import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';

/**
 * A load plan: the nodes of one record, in construction order. A node refers only to earlier nodes of its own plan. The
 * plan's value is its last node's value.
 */
export type LoadPlan = ReadonlyArray<LoadPlanNode>;

export type LoadPlanNode = FieldNode | ApplySelectionSetNode | SelectionSetNode;

/** Its value is the constructed field's `value`. */
export type FieldNode = {
  readonly kind: 'Field';
  /** Called when the node is constructed, not when the load plan's module is evaluated. */
  readonly field: () => FieldFn;
  readonly args: Args;
  /**
   * The index, in this plan, of the SelectionSet node whose value becomes `data`: the field's own braces. `null` when
   * its literal has no braces.
   */
  readonly dataIndex: number | null;
  /**
   * The plan for each record the field's value points to: every field selected under the field, merged over every
   * use site, and each use site's selection set. The field's `map` runs it once per record. `null` when no use site
   * writes braces under the field.
   */
  readonly nestedPlan: LoadPlan | null;
};

/**
 * One use site that writes braces under a field. Its value is the field's `map` over the nodes that the field's nested
 * plan constructed on each record, picking the value of node `selectionSetIndex` from them.
 */
export type ApplySelectionSetNode = {
  readonly kind: 'ApplySelectionSet';
  /** The index, in this plan, of the field's Field node. */
  readonly fieldIndex: number;
  /** The index, in that field's nested plan, of the SelectionSet node for this use site's braces. */
  readonly selectionSetIndex: number;
};

/** One set of braces on the record. Its value is an object: for each alias, the value of a node. */
export type SelectionSetNode = {
  readonly kind: 'SelectionSet';
  readonly selectionSet: SelectionSet;
};

declare const selectionNameBrand: unique symbol;
/** An alias in a selection set. */
export type SelectionName = string & { readonly [selectionNameBrand]: true };

declare const argumentNameBrand: unique symbol;
export type ArgumentName = string & { readonly [argumentNameBrand]: true };

/** One element per argument. */
export type Args = ReadonlyArray<{
  readonly name: ArgumentName;
  readonly value: ArgumentValue;
}>;

/**
 * One element per alias. `nodeIndex` is the index, in the plan that holds the SelectionSet node, of the node whose
 * value the alias gets.
 */
export type SelectionSet = ReadonlyArray<{
  readonly alias: SelectionName;
  readonly nodeIndex: number;
}>;

export type FieldParameters = { readonly [name: ArgumentName]: JsonValue };

export type ArgumentValue =
  | { readonly kind: 'Variable'; readonly name: VariableName }
  | { readonly kind: 'Literal'; readonly value: number | boolean | null }
  | { readonly kind: 'String'; readonly value: string }
  | {
      readonly kind: 'Object';
      readonly value: ReadonlyArray<readonly [string, ArgumentValue]>;
    }
  | { readonly kind: 'List'; readonly value: ReadonlyArray<ArgumentValue> };

declare const variableNameBrand: unique symbol;
export type VariableName = string & { readonly [variableNameBrand]: true };

export type Variables = { readonly [name: VariableName]: JsonValue };

export type JsonValue =
  | null
  | boolean
  | number
  | string
  | ReadonlyArray<JsonValue>
  | { readonly [key: string]: JsonValue };

export type FieldInput = {
  readonly data: unknown;
  readonly parameters: FieldParameters;
  /** The backing data of the record the field sits on. */
  readonly self: unknown;
};

/**
 * A field's function. Any value and any map: the runtime passes `value` through and calls `map` without reading either.
 * Each field declares its own `data`, `self`, value and map types, so the plan stores fields under `never` parameters,
 * which accept every field without a cast. The compiler guarantees that what the executor passes matches each
 * declaration.
 */
export type FieldFn = (input: never) => ItemCleanupPair<{
  readonly value: unknown;
  readonly map: (value: never, getSelectionSet: never) => unknown;
}>;

/** What the executor calls a field as. `FieldFn` erases each field's input and map; this is the one place they meet. */
type RunnableField = (input: FieldInput) => ItemCleanupPair<{
  readonly value: unknown;
  readonly map: (
    value: unknown,
    getSelectionSet: (record: unknown) => unknown,
  ) => unknown;
}>;

/** A node of a plan run on one record. */
type ConstructedNode = {
  readonly value: unknown;
  /**
   * The field's `map` over the nodes its nested plan constructed on each record, with `pick` applied to each record's
   * nodes. `null` for a node that is not a field and for a field without a nested plan.
   */
  readonly mapNestedNodes:
    | ((
        pick: (nestedNodes: ReadonlyArray<ConstructedNode>) => unknown,
      ) => unknown)
    | null;
};

/**
 * Runs `plan` on `record` and returns its last node's value, with the run's cleanup. The returned cleanup throws on a
 * second call: two owners disposing one value is a caller bug that a no-op would hide.
 */
export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const [nodes, cleanup] = runPlan(plan, variables, record);
  const last = nodes[nodes.length - 1];
  if (last === undefined) {
    throw new Error('loadEntrypoint: the plan has no nodes.');
  }

  let disposed = false;
  return [
    last.value,
    () => {
      if (disposed) {
        throw new Error(
          'loadEntrypoint: the cleanup should only be called once.',
        );
      }
      disposed = true;
      cleanup();
    },
  ];
}

/**
 * Constructs each node of `plan` on `record`, in order, once. A field's `map` runs the field's nested plan on each
 * record it hands over; the field's cleanup disposes those runs, in reverse, before the field's own cleanup. The run's
 * cleanup disposes the nodes in reverse. When a node throws, the constructed part of the run, including the nested runs
 * its fields started, is disposed in reverse, and the error is rethrown.
 */
function runPlan(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<ReadonlyArray<ConstructedNode>> {
  const nodes: ConstructedNode[] = [];
  const cleanups: CleanupFn[] = [];
  try {
    for (const [index, node] of plan.entries()) {
      switch (node.kind) {
        case 'Field': {
          // `FieldFn` takes `never` and returns a map over `never`; the plan pairs each field with its own input.
          const field = node.field() as unknown as RunnableField;
          const [item, cleanup] = field({
            data:
              node.dataIndex == null
                ? null
                : earlierNode(nodes, node.dataIndex, index).value,
            parameters: substitute(node.args, variables),
            self: record,
          });
          const nestedPlan = node.nestedPlan;
          if (nestedPlan == null) {
            nodes.push({ value: item.value, mapNestedNodes: null });
            cleanups.push(cleanup);
            break;
          }
          const nestedCleanups: CleanupFn[] = [];
          // Kept before `map` runs the nested plan, so that a nested run that throws disposes this field and the runs
          // it already started.
          cleanups.push(() => disposeInReverse([cleanup, ...nestedCleanups]));
          const nestedNodes = item.map(item.value, (target) => {
            const [run, runCleanup] = runPlan(nestedPlan, variables, target);
            nestedCleanups.push(runCleanup);
            return run;
          });
          nodes.push({
            value: item.value,
            // `map` composes, so the function it is given here receives what the function above returned.
            mapNestedNodes: (pick) =>
              item.map(nestedNodes, (run) =>
                pick(run as ReadonlyArray<ConstructedNode>),
              ),
          });
          break;
        }
        case 'ApplySelectionSet': {
          const mapNestedNodes = earlierNode(
            nodes,
            node.fieldIndex,
            index,
          ).mapNestedNodes;
          if (mapNestedNodes == null) {
            throw new Error(
              `loadEntrypoint: node ${index} applies a selection set to node ${node.fieldIndex}, which is not a field with a nested plan.`,
            );
          }
          const selectionSetIndex = node.selectionSetIndex;
          nodes.push({
            value: mapNestedNodes(
              (nestedNodes) => nestedNode(nestedNodes, selectionSetIndex).value,
            ),
            mapNestedNodes: null,
          });
          break;
        }
        case 'SelectionSet': {
          nodes.push({
            value: selectionData(node.selectionSet, nodes, index),
            mapNestedNodes: null,
          });
          break;
        }
      }
    }
  } catch (error) {
    throwAll(
      [error, ...runInReverse(cleanups)],
      'loadEntrypoint: a field threw, and cleaning up the constructed fields threw.',
    );
  }
  return [nodes, () => disposeInReverse(cleanups)];
}

function earlierNode(
  nodes: ReadonlyArray<ConstructedNode>,
  ref: number,
  index: number,
): ConstructedNode {
  // An index that is negative, fractional or not before `index` names no node.
  const node = ref < index ? nodes[ref] : undefined;
  if (node === undefined) {
    throw new Error(
      `loadEntrypoint: node ${index} refers to node ${ref}, which does not come before it.`,
    );
  }
  return node;
}

/** The node at `ref` of a nested run, which an ApplySelectionSet node picks once the run is complete. */
function nestedNode(
  nestedNodes: ReadonlyArray<ConstructedNode>,
  ref: number,
): ConstructedNode {
  const node = nestedNodes[ref];
  if (node === undefined) {
    throw new Error(`loadEntrypoint: the nested plan has no node ${ref}.`);
  }
  return node;
}

function selectionData(
  selectionSet: SelectionSet,
  nodes: ReadonlyArray<ConstructedNode>,
  index: number,
): { readonly [alias: SelectionName]: unknown } {
  return Object.fromEntries(
    selectionSet.map(({ alias, nodeIndex }) => [
      alias,
      earlierNode(nodes, nodeIndex, index).value,
    ]),
  );
}

/** An absent variable is an omitted optional argument. */
function substitute(args: Args, variables: Variables): FieldParameters {
  return Object.fromEntries(
    args.flatMap(({ name, value }) => {
      const substituted = argumentValue(value, variables);
      return substituted === undefined ? [] : [[name, substituted]];
    }),
  );
}

function argumentValue(
  value: ArgumentValue,
  variables: Variables,
): JsonValue | undefined {
  switch (value.kind) {
    case 'Variable':
      return Object.hasOwn(variables, value.name)
        ? variables[value.name]
        : undefined;
    case 'Literal':
    case 'String':
      return value.value;
    case 'Object':
      return Object.fromEntries(
        value.value.map(([name, entry]) => [
          name,
          argumentValue(entry, variables) ?? null,
        ]),
      );
    case 'List':
      return value.value.map((item) => argumentValue(item, variables) ?? null);
  }
}

function runInReverse(
  cleanups: ReadonlyArray<CleanupFn>,
): ReadonlyArray<unknown> {
  const errors: unknown[] = [];
  for (const cleanup of [...cleanups].reverse()) {
    try {
      cleanup();
    } catch (error) {
      errors.push(error);
    }
  }
  return errors;
}

/** Calls every cleanup, last first, and throws what they threw. */
function disposeInReverse(cleanups: ReadonlyArray<CleanupFn>): void {
  const errors = runInReverse(cleanups);
  if (errors.length > 0) {
    throwAll(errors, 'loadEntrypoint: more than one cleanup threw.');
  }
}

function throwAll(errors: ReadonlyArray<unknown>, message: string): never {
  if (errors.length === 1) {
    throw errors[0];
  }
  throw new AggregateError(errors, message);
}
