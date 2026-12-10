// Mirrors demos/construction/src/friends.tsx. FriendList builds DOM elements in place of React elements; the field is
// the same.
// User.friends, converted by hand like the fields in User.ts, and the components that render its value.
import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import {
  type ConstructedField,
  type PromiseWrapper,
  readPromise,
} from '@isograph/runtime';
import { boundary, type Component, element } from './dom';
import {
  mergedSelectionSetOfNullablePromiseWrapper,
  fetchDisposable,
  readerSelectionSetOfNullablePromiseWrapper,
  mapPromiseWrapper,
} from './promiseHelpers';
import type { User } from './User';

/**
 * A friend in HomePage's selection: the selection set `{ FriendCard }` on that friend, there once the friend's record
 * is, and null when there is no such user.
 */
export type Friend = PromiseWrapper<{
  readonly FriendCard: Component<{ size: number }>;
} | null>;

/**
 * The `mergedSelectionSet` function of a field that leads to a list of records, each through a wrapper of its own,
 * where a record can be null.
 */
const mergedSelectionSetOfListOfNullablePromiseWrappers =
  <R>(list: ReadonlyArray<PromiseWrapper<R | null>>) =>
  <C>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ): ItemCleanupPair<ReadonlyArray<PromiseWrapper<C | null>>> =>
    joinCleanups(
      ...list.map((wrapper) =>
        mergedSelectionSetOfNullablePromiseWrapper(wrapper)(constructRecord),
      ),
    );

/**
 * The `readerSelectionSet` function of such a field. A reader gets a list with one wrapper per record, of its object or
 * of null.
 */
const readerSelectionSetOfListOfNullablePromiseWrappers = <C, T extends object>(
  constructed: ReadonlyArray<PromiseWrapper<C | null>>,
  read: (constructedRecord: C) => T,
): ReadonlyArray<PromiseWrapper<T | null>> =>
  constructed.map((wrapper) =>
    readerSelectionSetOfNullablePromiseWrapper(wrapper, read),
  );

// A list. executeEntrypoint constructs it once, like any other field, and does not know that its value is a list: the
// list is the business of the field's `mergedSelectionSet` and `readerSelectionSet` functions. The ids are on the
// user's record, so the list exists as soon as the field does. Each friend is its own request, and all friends start in
// parallel when the field is constructed. The value is one PromiseWrapper of the friend's JSON per id, and
// `mergedSelectionSet` constructs the fields selected under `friends` on each friend's record once it arrives, and
// returns one cleanup for all of them. The field's own cleanup cancels every request that has not ended.

// export const friends = iso(`
//   field User.friends to Array<User> @disposable
// `)(({
//   self,
// }: {
//   readonly self: typeof User;
// }): ItemCleanupPair<ConstructedField<typeof User>> => {
//   const [wrappers, cancel] = joinCleanups(
//     ...self.friendIds.map((id) =>
//       fetchDisposable<typeof User | null>(`/users/${id}`),
//     ),
//   );
//   return [
//     {
//       noSelectionSet: () =>
//         wrappers.map((wrapper) =>
//           mapPromiseWrapper(wrapper, (record) => record != null),
//         ),
//       mergedSelectionSet:
//         mergedSelectionSetOfListOfNullablePromiseWrappers(wrappers),
//       readerSelectionSet: readerSelectionSetOfListOfNullablePromiseWrappers,
//     },
//     cancel,
//   ];
// });
export const friends = ({
  self,
}: {
  readonly self: typeof User;
}): ItemCleanupPair<ConstructedField<typeof User>> => {
  const [wrappers, cancel] = joinCleanups(
    ...self.friendIds.map((id) =>
      fetchDisposable<typeof User | null>(`/users/${id}`),
    ),
  );
  return [
    {
      noSelectionSet: () =>
        wrappers.map((wrapper) =>
          mapPromiseWrapper(wrapper, (record) => record != null),
        ),
      mergedSelectionSet:
        mergedSelectionSetOfListOfNullablePromiseWrappers(wrappers),
      readerSelectionSet: readerSelectionSetOfListOfNullablePromiseWrappers,
    },
    cancel,
  ];
};

/** A fixed-size box per friend, so the fallback and the loaded card take the same space and nothing moves. */
export const FRIEND_SLOT = {
  width: '170px',
  height: '40px',
  display: 'flex',
  alignItems: 'center',
} as const;

/**
 * Gives each friend its own fixed-size boundary, which shows "Loading friend..." until that friend's record arrives:
 * reading the friend's selection set with readPromise throws until then. Then it shows the friend's FriendCard, or "No
 * friend" when there is no such user. FriendCard puts the friend's image in a boundary of its own.
 */
export function FriendList({
  friends,
}: {
  readonly friends: ReadonlyArray<Friend>;
}): HTMLElement {
  return element(
    'div',
    { display: 'flex', gap: '16px' },
    ...friends.map((friend) =>
      boundary(FRIEND_SLOT, 'Loading friend...', function render() {
        const data = readPromise(friend);
        return data == null
          ? element('span', {}, 'No friend')
          : data.FriendCard({ size: 32 });
      }),
    ),
  );
}
