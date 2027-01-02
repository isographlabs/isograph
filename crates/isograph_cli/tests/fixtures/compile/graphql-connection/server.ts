type Pet = {
  readonly id: string;
  readonly name: string;
  readonly friends: (page: {
    readonly first: number;
    readonly after?: string;
  }) => unknown;
};

const pet = (
  id: string,
  name: string,
  friends: () => ReadonlyArray<Pet | null>,
): Pet => ({
  id,
  name,
  friends: ({ first, after = '0' }) => {
    const end = Number(after) + first;
    return {
      nodes: friends().slice(Number(after), end),
      pageInfo: {
        hasNextPage: end < friends().length,
        endCursor: String(end),
      },
    };
  },
});

const makayla = pet('1', 'Makayla', () => [mimi, null, henry]);
const mimi = pet('2', 'Mimi', () => [makayla, henry]);
const henry = pet('3', 'Henry', () => []);

export const rootValue = {
  pet: ({ id }: { readonly id: string }) =>
    [makayla, mimi].find((pet) => pet.id === id),
};

export const args = { 'fn() => Page': [] };
