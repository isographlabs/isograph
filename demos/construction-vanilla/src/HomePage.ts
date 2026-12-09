// Mirrors demos/construction/src/HomePage.tsx. The value is a Component (dom.ts) that builds the page's DOM, and each
// React Suspense boundary is a fixed-size `boundary`.
// Query.HomePage, converted by hand like the fields in User.ts.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { type PromiseWrapper, readPromise } from '@isograph/runtime';
import { boundary, type Component, element } from './dom';
import { type Friend, FRIEND_SLOT, FriendList } from './friends';
import { log } from './log';
import { applyDirectly, type Mappable } from './promiseHelpers';

/** A label row. */
const LABEL = { margin: '0', height: '24px', lineHeight: '24px' };

/** The avatar's row: the height of the 48 px avatar. */
const USER_SLOT = { height: '48px', display: 'flex', alignItems: 'center' };

/** The friends row: the height of one friend's box. */
const FRIENDS_SLOT = { height: '40px', display: 'flex', alignItems: 'center' };

/**
 * The whole user section, fixed to the height of its loaded contents (three labels, the avatar's row, the best friend's
 * box and the friends row), so the fallback and the loaded section take the same space and nothing moves.
 */
const USER_SECTION = {
  height: `${3 * 24 + 48 + 40 + 40}px`,
  display: 'flex',
  flexDirection: 'column',
};

// data.user is what user's map returned for the braces under `user`: readPromise(data.user) throws the pending promise
// until the user's record arrives, and is null when there is no user. One boundary, "Loading
// user...", covers the whole user section. Then user.Avatar shows the avatar. readPromise(user.bestFriend) throws,
// inside its own boundary, until the best friend's record arrives; then the best friend's FriendCard shows the name next
// to a boundary of its own that shows "Loading image..." until the image is loaded. user.friends is the friends list;
// each friend shows its own fallback, and each friend's image another. Each step of the waterfall is
// visible, and every boundary has a fixed size, so nothing moves when a fallback is replaced.

// export const HomePage = iso(`
//   field Query.HomePage {
//     user {
//       Avatar
//       bestFriend {
//         FriendCard
//       }
//       friends {
//         FriendCard
//       }
//     }
//   }
// `)(({
//   data,
// }: {
//   readonly data: {
//     readonly user: PromiseWrapper<{
//       readonly Avatar: Component<{ size: number }>;
//       readonly bestFriend: Friend;
//       readonly friends: ReadonlyArray<Friend>;
//     } | null>;
//   };
// }): ItemCleanupPair<Mappable<Component<{}>, Component<{}>>> => {
//   log('creating HomePage');
//   return [
//     {
//       value: () =>
//         element(
//           'main',
//           {},
//           boundary(USER_SECTION, 'Loading user...', () => {
//             const user = readPromise(data.user);
//             if (user == null) {
//               return element('p', LABEL, 'No user');
//             }
//             return element(
//               'div',
//               { display: 'flex', flexDirection: 'column' },
//               element('p', LABEL, 'User'),
//               element('div', USER_SLOT, user.Avatar({ size: 48 })),
//               element('p', LABEL, 'Best friend'),
//               boundary(FRIEND_SLOT, 'Loading best friend...', () => {
//                 const bestFriend = readPromise(user.bestFriend);
//                 return bestFriend == null
//                   ? element('span', {}, 'No best friend')
//                   : bestFriend.FriendCard({ size: 32 });
//               }),
//               element('p', LABEL, 'Friends'),
//               element(
//                 'div',
//                 FRIENDS_SLOT,
//                 FriendList({ friends: user.friends }),
//               ),
//             );
//           }),
//         ),
//       map: applyDirectly,
//     },
//     () => log('destroying HomePage'),
//   ];
// });
export const HomePage = ({
  data,
}: {
  readonly data: {
    readonly user: PromiseWrapper<{
      readonly Avatar: Component<{ size: number }>;
      readonly bestFriend: Friend;
      readonly friends: ReadonlyArray<Friend>;
    } | null>;
  };
}): ItemCleanupPair<Mappable<Component<{}>, Component<{}>>> => {
  log('creating HomePage');
  return [
    {
      value: () =>
        element(
          'main',
          {},
          boundary(USER_SECTION, 'Loading user...', () => {
            const user = readPromise(data.user);
            if (user == null) {
              return element('p', LABEL, 'No user');
            }
            return element(
              'div',
              { display: 'flex', flexDirection: 'column' },
              element('p', LABEL, 'User'),
              element('div', USER_SLOT, user.Avatar({ size: 48 })),
              element('p', LABEL, 'Best friend'),
              boundary(FRIEND_SLOT, 'Loading best friend...', () => {
                const bestFriend = readPromise(user.bestFriend);
                return bestFriend == null
                  ? element('span', {}, 'No best friend')
                  : bestFriend.FriendCard({ size: 32 });
              }),
              element('p', LABEL, 'Friends'),
              element(
                'div',
                FRIENDS_SLOT,
                FriendList({ friends: user.friends }),
              ),
            );
          }),
        ),
      map: applyDirectly,
    },
    () => log('destroying HomePage'),
  ];
};
