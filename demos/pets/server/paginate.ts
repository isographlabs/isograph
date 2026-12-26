import { GraphQLError } from 'graphql';

export type PageArguments = {
  readonly first: number;
  readonly after?: string | null;
};

type Page<T> = {
  readonly edges: ReadonlyArray<{ readonly cursor: string; readonly node: T }>;
  readonly pageInfo: {
    readonly hasNextPage: boolean;
    readonly hasPreviousPage: boolean;
    readonly startCursor: string | null;
    readonly endCursor: string | null;
  };
};

/** The cursor of an item is its ID. */
export function paginate<T extends { readonly id: string }>(
  items: ReadonlyArray<T>,
  { first, after }: PageArguments,
): Page<T> {
  const previous =
    after == null ? -1 : items.findIndex(({ id }) => id === after);
  if (after != null && previous === -1) {
    throw new GraphQLError(`There is no item with the cursor "${after}".`);
  }
  const start = previous + 1;
  const edges = slice(items, start, first).map((node) => ({
    cursor: node.id,
    node,
  }));
  return {
    edges,
    pageInfo: {
      hasNextPage: start + edges.length < items.length,
      hasPreviousPage: start > 0,
      startCursor: edges.at(0)?.cursor ?? null,
      endCursor: edges.at(-1)?.cursor ?? null,
    },
  };
}

/** A limit of `null` returns all items after the skipped ones. */
export function slice<T>(
  items: ReadonlyArray<T>,
  skip: number,
  limit: number | null | undefined,
): ReadonlyArray<T> {
  if (skip < 0 || (limit != null && limit < 0)) {
    throw new GraphQLError('A number of items cannot be negative.');
  }
  return items.slice(skip, limit == null ? undefined : skip + limit);
}
