// User.friends, converted by hand like the fields in User.tsx, and the components that render its value.
import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import {
  type PromiseWrapper,
  readPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import { Suspense } from 'react';
import type { Component } from './component';
import { chainDisposable, fetchDisposable } from './promiseHelpers';
import type { User } from './User';

/**
 * A friend in HomePage's selection: the selection set `{ FriendCard }` on that friend, there once the friend's record
 * is, and null when there is no such user.
 */
export type Friend = PromiseWrapper<{
  readonly FriendCard: Component<{ size: number }>;
} | null>;

// A list, handled entirely inside this field: loadEntrypoint constructs it once, like any other field, and does not
// know that its value is a list. The ids are on the user's record, so the list exists as soon as the field does. Each
// friend is its own request, and all friends start in parallel; once a friend's record arrives, the field loads the
// selection set written under `friends` on it. The cleanup cancels every request and disposes every loaded selection
// set.

// export const friends = iso(`
//   field User.friends to Array<User>
// `)(({ self, getSelectionSet }) =>
//   joinCleanups(
//     ...self.friendIds.map((id) => {
//       const [response, cancel] = fetchDisposable(`/users/${id}`);
//       const [value, dispose] = chainDisposable(response, (json) => {
//         if (json === null) return [wrapResolvedValue(null), () => {}];
//         const [selectionSet, cleanup] = getSelectionSet(json);
//         return [wrapResolvedValue(selectionSet), cleanup];
//       });
//       return [value, () => { dispose(); cancel(); }];
//     }),
//   ),
// );
export const friends = <T extends object>({
  self,
  getSelectionSet,
}: {
  readonly self: User;
  readonly getSelectionSet: (record: User) => ItemCleanupPair<T>;
}): ItemCleanupPair<ReadonlyArray<PromiseWrapper<T | null>>> =>
  joinCleanups(
    ...self.friendIds.map((id): ItemCleanupPair<PromiseWrapper<T | null>> => {
      const [response, cancel] = fetchDisposable<User | null>(`/users/${id}`);
      const [value, dispose] = chainDisposable<User | null, T | null>(
        response,
        (json) => {
          if (json == null) {
            return [wrapResolvedValue(null), () => {}];
          }
          const [selectionSet, cleanup] = getSelectionSet(json);
          return [wrapResolvedValue(selectionSet), cleanup];
        },
      );
      return [
        value,
        () => {
          dispose();
          cancel();
        },
      ];
    }),
  );

/** A fixed-size box per friend, so the fallback and the loaded card take the same space and nothing moves. */
export const FRIEND_SLOT = {
  width: 170,
  height: 40,
  display: 'flex',
  alignItems: 'center',
} as const;

/**
 * Gives each friend its own fixed-size box and boundary, which shows "Loading friend..." until that friend's record
 * arrives. FriendCard puts the friend's image in a boundary of its own.
 */
export function FriendList({
  friends,
}: {
  readonly friends: ReadonlyArray<Friend>;
}) {
  return (
    <div style={{ display: 'flex', gap: 16 }}>
      {friends.map((friend, index) => (
        <div key={index} style={FRIEND_SLOT}>
          <Suspense fallback={<span>Loading friend...</span>}>
            <FriendItem friend={friend} />
          </Suspense>
        </div>
      ))}
    </div>
  );
}

/**
 * Reads the friend's selection set, which suspends until the friend's record arrives, then shows the friend's
 * FriendCard, or "No friend" when there is no such user.
 */
function FriendItem({ friend }: { readonly friend: Friend }) {
  const data = readPromise(friend);
  return data == null ? <span>No friend</span> : <data.FriendCard size={32} />;
}
