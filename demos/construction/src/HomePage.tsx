// Query.HomePage, converted by hand like the fields in User.tsx.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { readPromise } from '@isograph/runtime';
import { Suspense } from 'react';
import type { Component } from './component';
import { type Friend, FRIEND_SLOT, FriendList } from './friends';
import { log } from './log';
import type { UserCarrier } from './User';

/** A label row. */
const LABEL = { margin: 0, height: 24, lineHeight: '24px' } as const;

/** The avatar's row: the height of the 48 px avatar. */
const USER_SLOT = {
  height: 48,
  display: 'flex',
  alignItems: 'center',
} as const;

/**
 * The whole user section, fixed to the height of its loaded contents (three labels, the avatar's row, the best friend's
 * box and the friends row), so the fallback and the loaded section take the same space and nothing moves.
 */
const USER_SECTION = {
  height: 3 * 24 + 48 + 40 + 40,
  display: 'flex',
  flexDirection: 'column',
} as const;

// data.user is the selection set on the user's record, in User's carrier: readPromise(data.user), the carrier's read,
// suspends until the user's record arrives and is null when there is no user. One boundary, "Loading user...", covers
// the whole user section. Then user.Avatar shows the avatar. readPromise(user.bestFriend) suspends, inside its own
// boundary, until the best friend's record arrives; then the best friend's FriendCard shows the name, and suspends again,
// inside its own boundary, until the image is loaded. user.friends is the friends list; the list and each friend
// suspend inside their own boundaries, and each friend's image inside another. Each step of the waterfall is visible.
// The reading components are created once per HomePage, in the field's constructor, not on each render.

// export const HomePage = iso(`
//   field Query.HomePage {
//     user { Avatar bestFriend { FriendCard } friends { FriendCard } }
//   }
// `)(({ data }): ItemCleanupPair<Component<{}>> => {
//   console.log('creating HomePage');
//   const BestFriend = ({ bestFriend }: { bestFriend: Friend }) => {
//     const friend = readPromise(bestFriend);
//     return friend === null ? <span>No best friend</span> : <friend.FriendCard size={32} />;
//   };
//   const UserSection = () => {
//     const user = readPromise(data.user);
//     if (user === null) return <p style={LABEL}>No user</p>;
//     return (
//       <>
//         <p style={LABEL}>User</p>
//         <div style={USER_SLOT}><user.Avatar size={48} /></div>
//         <p style={LABEL}>Best friend</p>
//         <div style={FRIEND_SLOT}>
//           <Suspense fallback={<span>Loading best friend...</span>}><BestFriend bestFriend={user.bestFriend} /></Suspense>
//         </div>
//         <p style={LABEL}>Friends</p>
//         <Suspense fallback={<div style={{ height: 40 }}>Loading friends...</div>}><FriendList friends={user.friends} /></Suspense>
//       </>
//     );
//   };
//   return [
//     () => (
//       <main>
//         <div style={USER_SECTION}>
//           <Suspense fallback={<p style={LABEL}>Loading user...</p>}><UserSection /></Suspense>
//         </div>
//       </main>
//     ),
//     () => console.log('destroying HomePage'),
//   ];
// });
export const HomePage = ({
  data,
}: {
  readonly data: {
    readonly user: UserCarrier<{
      readonly Avatar: Component<{ size: number }>;
      readonly bestFriend: Friend;
      readonly friends: UserCarrier<ReadonlyArray<Friend>>;
    } | null>;
  };
}): ItemCleanupPair<Component<{}>> => {
  log('creating HomePage');
  const BestFriend = ({ bestFriend }: { readonly bestFriend: Friend }) => {
    const friend = readPromise(bestFriend);
    return friend == null ? (
      <span>No best friend</span>
    ) : (
      <friend.FriendCard size={32} />
    );
  };
  const UserSection = () => {
    const user = readPromise(data.user);
    if (user == null) {
      return <p style={LABEL}>No user</p>;
    }
    return (
      <>
        <p style={LABEL}>User</p>
        <div style={USER_SLOT}>
          <user.Avatar size={48} />
        </div>
        <p style={LABEL}>Best friend</p>
        <div style={FRIEND_SLOT}>
          <Suspense fallback={<span>Loading best friend...</span>}>
            <BestFriend bestFriend={user.bestFriend} />
          </Suspense>
        </div>
        <p style={LABEL}>Friends</p>
        <Suspense
          fallback={<div style={{ height: 40 }}>Loading friends...</div>}
        >
          <FriendList friends={user.friends} />
        </Suspense>
      </>
    );
  };
  return [
    () => (
      <main>
        <div style={USER_SECTION}>
          <Suspense fallback={<p style={LABEL}>Loading user...</p>}>
            <UserSection />
          </Suspense>
        </div>
      </main>
    ),
    () => log('destroying HomePage'),
  ];
};
