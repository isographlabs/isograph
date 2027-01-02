import type { ArgumentName } from '@isograph/runtime';
import type { GraphQLArgument } from './cellOf';
import type { GraphQLArguments } from './graphQLFieldKey';

export function inputObject(
  value: unknown,
  members: GraphQLArguments<GraphQLArgument>,
): unknown {
  const struct = value as Readonly<Record<ArgumentName, unknown>>;
  const object: Record<string, unknown> = {};
  for (const { name, convert } of members) {
    const member = convert(struct[name]);
    if (member !== undefined) object[name] = member;
  }
  return object;
}
