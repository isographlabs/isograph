// User.friends, converted by hand like the fields in User.tsx. It is a module of its own because it imports the friend
// item plan, which imports the fields in User.tsx.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  loadEntrypoint,
  type PromiseWrapper,
  readPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import { Suspense } from 'react';
import friendPlan from './__isograph/User/friends/load_plan';
import type { Component } from './component';
import { chainDisposable } from './promiseHelpers';
import type { User } from './User';

/** The value of a friend's item plan: the selection set `{ FriendCard }` on that friend. */
export type Friend = { readonly FriendCard: Component<{ size: number }> };

// A list, handled entirely inside this field: loadEntrypoint constructs it once, like any other field, and does not
// know that its value is a list. Once the user resolves, the field runs loadEntrypoint on the item plan (the selection
// set under `friends`, in HomePage's literal) once per friend id, with that id as the variable `id`; all friends start
// in parallel. The item plan is hand-written; the compiler would generate it. The cleanup destroys every item plan that
// started; if the user never resolved, no item plan started and there is nothing to destroy.

// export const friends = iso(`
//   field User.friends to Array<User>
// `)(({ self }): ItemCleanupPair<PromiseWrapper<ReadonlyArray<Friend>>> =>
//   chainDisposable(self, (u) => {
//     const items = (u?.friendIds ?? []).map((id) => loadEntrypoint(friendPlan, { id }));
//     return [
//       wrapResolvedValue(items.map(([friend]) => friend)),
//       () => items.forEach(([, cleanup]) => cleanup()),
//     ];
//   }),
// );
export const friends = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<PromiseWrapper<ReadonlyArray<Friend>>> =>
  chainDisposable(self, (u) => {
    // `loadEntrypoint` returns `unknown`; the compiler would type the item plan's value.
    const items = (u?.friendIds ?? []).map(
      (id) => loadEntrypoint(friendPlan, { id }) as ItemCleanupPair<Friend>,
    );
    return [
      wrapResolvedValue<ReadonlyArray<Friend>>(items.map(([friend]) => friend)),
      () => items.forEach(([, cleanup]) => cleanup()),
    ];
  });

/**
 * Suspends until the friends list exists, then gives each friend its own boundary, which shows until that friend's
 * record arrives. FriendCard puts the friend's image in a boundary of its own.
 */
/** A fixed-size box per friend, so the fallback and the loaded card take the same space and nothing moves. */
export const FRIEND_SLOT = {
  width: 170,
  height: 40,
  display: 'flex',
  alignItems: 'center',
} as const;

/** Suspends until the friends list exists, then gives each friend its own fixed-size box and boundary. */
export function FriendList({
  friends,
}: {
  readonly friends: PromiseWrapper<ReadonlyArray<Friend>>;
}) {
  return (
    <div style={{ display: 'flex', gap: 16 }}>
      {readPromise(friends).map((friend, index) => (
        <div key={index} style={FRIEND_SLOT}>
          <Suspense fallback={<span>Loading friend...</span>}>
            <friend.FriendCard size={32} />
          </Suspense>
        </div>
      ))}
    </div>
  );
}
