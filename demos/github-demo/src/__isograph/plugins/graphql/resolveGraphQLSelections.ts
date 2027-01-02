import type { DataId, ListDepth } from '@isograph/store';
import type { ResolvedGraphQLSelections } from './normalizeGraphQLResponse';
import type {
  GraphQLArgumentValue,
  Selections,
} from './validateGraphqlResponse';
import { graphQLFieldKey } from './graphQLFieldKey';

export function resolveGraphQLSelections(
  selections: Selections,
  id: DataId | null,
  variables: ReadonlyArray<unknown>,
): ResolvedGraphQLSelections {
  return selections.map((selection) => {
    const field = graphQLFieldKey(selection, ({ value }) =>
      resolveArgumentValue(value, id, variables),
    );
    const { responseKey } = selection;
    if (field.kind === 'StoreSelection.Scalar') {
      return {
        kind: field.kind,
        responseKey,
        key: field.key,
        listDepth: (selection.nullable.length - 1) as ListDepth,
      };
    }
    return {
      kind: field.kind,
      responseKey,
      key: field.key,
      type: field.link.type,
      identity: field.link.identity,
      listDepth: field.link.listDepth,
      selections: resolveGraphQLSelections(
        field.link.selections,
        id,
        variables,
      ),
    };
  });
}

function resolveArgumentValue(
  argument: GraphQLArgumentValue,
  id: DataId | null,
  variables: ReadonlyArray<unknown>,
): unknown {
  switch (argument.kind) {
    case 'GraphQLArgumentValue.Variable':
      return argument.value === 'Id' ? id : variables[argument.value];
    case 'GraphQLArgumentValue.Literal':
    case 'GraphQLArgumentValue.Enum':
      return argument.value;
    case 'GraphQLArgumentValue.List':
      return argument.items.map(
        (item) => resolveArgumentValue(item, id, variables) ?? null,
      );
    case 'GraphQLArgumentValue.Object': {
      const object: Record<string, unknown> = Object.create(null);
      for (const field of argument.fields) {
        const value = resolveArgumentValue(field.value, id, variables);
        if (value !== undefined) object[field.name] = value;
      }
      return object;
    }
  }
}
