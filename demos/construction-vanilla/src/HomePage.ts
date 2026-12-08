// Mirrors demos/construction/src/HomePage.tsx. The value is a Component (dom.ts) that builds the page's DOM, and each
// React Suspense boundary is a fixed-size `boundary`.
// Query.HomePage, converted by hand like the fields in User.ts.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { PromiseWrapper } from '@isograph/runtime';
import { boundary, type Component, element } from './dom';
import { type Friend, FRIEND_SLOT, FriendList } from './friends';
import { log } from './log';

/** The user's row: the height of the 48 px avatar, so the fallback and the avatar take the same space. */
const USER_SLOT = { height: '48px', display: 'flex', alignItems: 'center' };

/** The friends row: the height of one friend's box. */
const FRIENDS_SLOT = { height: '40px', display: 'flex', alignItems: 'center' };

// data.user.Avatar is Avatar's value on the user; its boundary shows "Loading user..." until the user's record arrives.
// data.user.bestFriend.FriendCard is FriendCard's value on the best friend; its boundary shows "Loading best friend..."
// until the best friend's record arrives, then the name shows next to a boundary of its own that shows "Loading
// image..." until the image is loaded. data.user.friends is the friends list; the list and each friend show their own
// fallback, and each friend's image another. Each step of the waterfall is visible, and every boundary has a fixed
// size, so nothing moves when a fallback is replaced.

// export const HomePage = iso(`
//   field Query.HomePage {
//     user { Avatar bestFriend { FriendCard } friends { FriendCard } }
//   }
// `)(({ data }): ItemCleanupPair<Component<{}>> => {
//   console.log('creating HomePage');
//   return [
//     () =>
//       element(
//         'main',
//         {},
//         element('p', {}, 'User'),
//         boundary(USER_SLOT, 'Loading user...', () => data.user.Avatar({ size: 48 })),
//         element('p', {}, 'Best friend'),
//         boundary(FRIEND_SLOT, 'Loading best friend...', () => data.user.bestFriend.FriendCard({ size: 32 })),
//         element('p', {}, 'Friends'),
//         boundary(FRIENDS_SLOT, 'Loading friends...', () => FriendList({ friends: data.user.friends })),
//       ),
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
    () =>
      element(
        'main',
        {},
        element('p', {}, 'User'),
        boundary(USER_SLOT, 'Loading user...', () =>
          data.user.Avatar({ size: 48 }),
        ),
        element('p', {}, 'Best friend'),
        boundary(FRIEND_SLOT, 'Loading best friend...', () =>
          data.user.bestFriend.FriendCard({ size: 32 }),
        ),
        element('p', {}, 'Friends'),
        boundary(FRIENDS_SLOT, 'Loading friends...', () =>
          FriendList({ friends: data.user.friends }),
        ),
      ),
    () => log('destroying HomePage'),
  ];
};
