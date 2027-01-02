import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { FieldName, GraphQLArguments } from './graphQLFieldKey';
import type { ResponseKey, ResponseObject } from './graphqlLinkValues';

declare const graphQLVariableIndexBrand: unique symbol;
export type GraphQLVariableIndex = number & {
  readonly [graphQLVariableIndexBrand]: true;
};
export type Selections = ReadonlyArray<Selection>;
type ArgumentBinding = {
  readonly name: ArgumentName;
  readonly value: GraphQLArgumentValue;
};
export type GraphQLArgumentValue =
  | {
      readonly kind: 'GraphQLArgumentValue.Variable';
      readonly value: GraphQLVariableIndex | 'Id';
    }
  | {
      readonly kind: 'GraphQLArgumentValue.Literal';
      readonly value: string | number | boolean | null;
    }
  | { readonly kind: 'GraphQLArgumentValue.Enum'; readonly value: string }
  | {
      readonly kind: 'GraphQLArgumentValue.List';
      readonly items: ReadonlyArray<GraphQLArgumentValue>;
    }
  | {
      readonly kind: 'GraphQLArgumentValue.Object';
      readonly fields: GraphQLArguments<ArgumentBinding>;
    };

export type Identity = 'Id' | 'Path' | 'Query';

export type Link = {
  readonly type: TypeName;
  readonly identity: Identity;
  readonly listDepth: ListDepth;
  readonly selections: Selections;
};

export type Selection = {
  readonly responseKey: ResponseKey;
  readonly field: FieldName;
  readonly args: GraphQLArguments<ArgumentBinding>;
  readonly nullable: ReadonlyArray<boolean>;
  readonly link: Link | null;
};

export function validateGraphqlResponse(
  data: ResponseObject,
  selections: Selections,
): void {
  for (const selection of selections) {
    if (Object.hasOwn(data, selection.responseKey)) {
      validateValue(data[selection.responseKey], selection, 0 as ListDepth);
    }
  }
}

function validateValue(
  value: unknown,
  selection: Selection,
  depth: ListDepth,
): void {
  if (value == null) {
    if (value !== undefined && selection.nullable[depth] !== true) {
      throw new Error(
        `The GraphQL response has null for ${selection.responseKey}.`,
      );
    }
    return;
  }
  if (depth + 1 < selection.nullable.length) {
    for (const item of value as ReadonlyArray<unknown>) {
      validateValue(item, selection, (depth + 1) as ListDepth);
    }
  } else if (selection.link != null) {
    validateGraphqlResponse(value as ResponseObject, selection.link.selections);
  }
}
