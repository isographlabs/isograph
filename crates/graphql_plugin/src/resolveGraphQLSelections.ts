import type { DataId, ListDepth } from '@isograph/store';
import type { ResolvedGraphQLSelections } from './normalizeGraphQLResponse';
import type { Selections } from './validateGraphqlResponse';
import { graphQLFieldKey } from './graphQLFieldKey';

export function resolveGraphQLSelections(
  selections: Selections,
  id: DataId | null,
  variables: ReadonlyArray<unknown>,
): ResolvedGraphQLSelections {
  return selections.map((selection) => {
    const field = graphQLFieldKey(selection, ({ value }) =>
      value === 'Id' ? id : variables[value],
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
      listDepth: field.link.listDepth,
      selections: resolveGraphQLSelections(
        field.link.selections,
        id,
        variables,
      ),
    };
  });
}
