// Query.HomePage, converted by hand like the fields in User.tsx.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { PromiseWrapper } from '@isograph/runtime';
import { Suspense } from 'react';
import type { Component } from './component';
import { type Friend, FRIEND_SLOT, FriendList } from './friends';
import { log } from './log';

// data.user.Avatar is Avatar's value on the user; it suspends until the user's record arrives.
// data.user.bestFriend.FriendCard is FriendCard's value on the best friend; it suspends until the best friend's record
// arrives, then shows the name and suspends again, inside its own boundary, until the image is loaded.
// data.user.friends is the friends list; the list and each friend suspend inside their own boundaries, and each
// friend's image inside another. Each step of the waterfall is visible.

// export const HomePage = iso(`
//   field Query.HomePage {
//     user { Avatar bestFriend { FriendCard } friends { FriendCard } }
//   }
// `)(({ data }): ItemCleanupPair<Component<{}>> => {
//   console.log('creating HomePage');
//   return [
//     () => (
//       <main>
//         <Suspense fallback={<p>Loading user...</p>}><data.user.Avatar size={48} /></Suspense>
//         <Suspense fallback={<p>Loading best friend...</p>}><data.user.bestFriend.FriendCard size={32} /></Suspense>
//         <Suspense fallback={<p>Loading friends...</p>}><FriendList friends={data.user.friends} /></Suspense>
//       </main>
//     ),
//     () => console.log('destroying HomePage'),
//   ];
// });
export const HomePage = ({
  data,
}: {
  readonly data: {
    readonly user: {
      readonly Avatar: Component<{ size: number }>;
      readonly bestFriend: { readonly FriendCard: Component<{ size: number }> };
      readonly friends: PromiseWrapper<ReadonlyArray<Friend>>;
    };
  };
}): ItemCleanupPair<Component<{}>> => {
  log('creating HomePage');
  return [
    () => (
      <main>
        <p>User</p>
        <Suspense fallback={<p>Loading user...</p>}>
          <data.user.Avatar size={48} />
        </Suspense>
        <p>Best friend</p>
        <div style={FRIEND_SLOT}>
          <Suspense fallback={<span>Loading best friend...</span>}>
            <data.user.bestFriend.FriendCard size={32} />
          </Suspense>
        </div>
        <p>Friends</p>
        <Suspense
          fallback={<div style={{ height: 40 }}>Loading friends...</div>}
        >
          <FriendList friends={data.user.friends} />
        </Suspense>
      </main>
    ),
    () => log('destroying HomePage'),
  ];
};
