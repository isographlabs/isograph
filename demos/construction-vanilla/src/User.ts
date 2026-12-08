// Mirrors demos/construction/src/User.tsx. The fields that render return a Component (dom.ts), a function that builds a
// DOM element, in place of a React component; the other fields are the same.
// The entities, and every field on them that HomePage's selection reaches except User.friends (friends.ts) and
// Query.HomePage (HomePage.ts): the iso literals the user writes, converted by hand. Each literal sits in a comment
// directly above the code it turns into; there is no compiler and no Babel plugin. There is no schema: every entity and
// every field, scalars included, is declared in these three files. The runtime knows nothing about time: User's
// declaration names the carrier that wraps a User record's backing data, PromiseWrapper, and gives the carrier's `map`;
// each field decides what to do with that. The PromiseWrapper helpers are a library, not the runtime. The literals'
// `console.log` calls become `log`, which also writes to the log shown under the app.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  type PromiseWrapper,
  readPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import { boundary, type Component, element } from './dom';
import { log } from './log';
import {
  chainDisposable,
  fetchDisposable,
  fetchImageDisposable,
  mapPromiseWrapper,
} from './promiseHelpers';

type UserJson = {
  readonly name: string;
  readonly avatarUrl: string;
  readonly bestFriendId: string | null;
  readonly friendIds: ReadonlyArray<string>;
};

// Entities. Each declaration gives the type of a record's value and the carrier that wraps it, with the carrier's
// `map`. A record's backing data, the `self` its fields receive, is its value in the carrier. A generated selection-set
// field on a record calls its entity's `map` and never names the carrier, so it waits for the record exactly as the
// carrier does. The carrier also supplies the read function: readers of User data call readPromise because User's
// carrier is PromiseWrapper. `entity` declarations are not supported, so each entity is a type alias for its backing
// data plus a constant with the carrier's `map`.

// Query is the root entity; its one record is the load plan's root node, whose value is null and always exists. Its
// carrier wraps nothing, so `map` applies the function directly, and a selection set on it is `identity`.
// iso(`entity Query`)<null>({ map: (self, f) => f(self) });
export type Query = null;
export const Query = {
  map: <T, U>(self: T, f: (value: T) => U): U => f(self),
};

// A User record's value is the user's JSON, or null when there is no such user. Its carrier is PromiseWrapper.
// iso(`entity User`)<UserJson | null>({ map: mapPromiseWrapper });
export type UserCarrier<T> = PromiseWrapper<T>;
export type User = UserCarrier<UserJson | null>;
export const User = { map: mapPromiseWrapper };

// A `to User` field's value is the data backing a User record. Nested selections sit on that record.

// export const user = iso(`
//   field Query.user to User
// `)((): ItemCleanupPair<PromiseWrapper<UserJson | null>> => fetchDisposable('/user'));
export const user = (): ItemCleanupPair<PromiseWrapper<UserJson | null>> =>
  fetchDisposable('/user');

// Scalars are fields too. Every field receives `self`, the backing data of the record it sits on.

// export const bestFriendId = iso(`
//   field User.bestFriendId
// `)(({ self }): ItemCleanupPair<UserCarrier<string | null>> => [User.map(self, (u) => u?.bestFriendId ?? null), () => {}]);
export const bestFriendId = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<UserCarrier<string | null>> => [
  User.map(self, (u) => u?.bestFriendId ?? null),
  () => {},
];

// export const name = iso(`
//   field User.name
// `)(({ self }): ItemCleanupPair<UserCarrier<string | null>> => [User.map(self, (u) => u?.name ?? null), () => {}]);
export const name = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<UserCarrier<string | null>> => [
  User.map(self, (u) => u?.name ?? null),
  () => {},
];

// export const avatarUrl = iso(`
//   field User.avatarUrl
// `)(({ self }): ItemCleanupPair<UserCarrier<string | null>> => [User.map(self, (u) => u?.avatarUrl ?? null), () => {}]);
export const avatarUrl = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<UserCarrier<string | null>> => [
  User.map(self, (u) => u?.avatarUrl ?? null),
  () => {},
];

// The record a friend's item plan starts from: the plan's root node, which sits on no record. `id` is the plan's
// variable.

// export const userById = iso(`
//   field Query.userById($id: ID!) to User
// `)(({ parameters }): ItemCleanupPair<PromiseWrapper<UserJson | null>> => fetchDisposable(`/users/${parameters.id}`));
export const userById = ({
  parameters,
}: {
  readonly parameters: { readonly id: string };
}): ItemCleanupPair<PromiseWrapper<UserJson | null>> =>
  fetchDisposable(`/users/${parameters.id}`);

// The fetch starts once bestFriendId resolves.

// export const bestFriend = iso(`
//   field User.bestFriend to User {
//     bestFriendId
//   }
// `)(({ data }): ItemCleanupPair<PromiseWrapper<UserJson | null>> =>
//   chainDisposable(data.bestFriendId, (id) => (id === null ? [wrapResolvedValue(null), () => {}] : fetchDisposable(`/users/${id}`))),
// );
export const bestFriend = ({
  data,
}: {
  readonly data: { readonly bestFriendId: UserCarrier<string | null> };
}): ItemCleanupPair<PromiseWrapper<UserJson | null>> =>
  chainDisposable(data.bestFriendId, (id) =>
    id == null
      ? [wrapResolvedValue(null), () => {}]
      : fetchDisposable(`/users/${id}`),
  );

/** An `img` of `url`, `size` pixels wide; an empty `span` when there is no URL. */
function avatarImage(url: string | null, size: number): HTMLElement {
  if (url == null) {
    return element('span', {});
  }
  const image = element('img', {});
  image.src = url;
  image.width = size;
  return image;
}

// No `to`: Avatar's value is opaque to Isograph (here a Component<{ size: number }>, a function that builds an
// element). Rendering only reads: readPromise, the read function of User's carrier, throws the pending promise until
// the URL exists, and the enclosing boundary shows its fallback until then.

// export const Avatar = iso(`
//   field User.Avatar {
//     avatarUrl
//   }
// `)(({ data }): ItemCleanupPair<Component<{ size: number }>> => {
//   console.log('creating Avatar');
//   return [
//     ({ size }) => avatarImage(readPromise(data.avatarUrl), size),
//     () => console.log('destroying Avatar'),
//   ];
// });
export const Avatar = ({
  data,
}: {
  readonly data: { readonly avatarUrl: UserCarrier<string | null> };
}): ItemCleanupPair<Component<{ size: number }>> => {
  log('creating Avatar');
  return [
    ({ size }) => avatarImage(readPromise(data.avatarUrl), size),
    () => log('destroying Avatar'),
  ];
};

// The image load starts once avatarUrl resolves. The value is the image's URL, which resolves once the image is loaded.

// export const image = iso(`
//   field User.image {
//     avatarUrl
//   }
// `)(({ data }): ItemCleanupPair<PromiseWrapper<string | null>> =>
//   chainDisposable<string | null, string | null>(data.avatarUrl, (url) =>
//     url == null ? [wrapResolvedValue(null), () => {}] : fetchImageDisposable(url),
//   ),
// );
export const image = ({
  data,
}: {
  readonly data: { readonly avatarUrl: UserCarrier<string | null> };
}): ItemCleanupPair<PromiseWrapper<string | null>> =>
  chainDisposable<string | null, string | null>(data.avatarUrl, (url) =>
    url == null
      ? [wrapResolvedValue(null), () => {}]
      : fetchImageDisposable(url),
  );

// Avatar renders as soon as the URL exists; FriendAvatar waits until the image is loaded.

// export const FriendAvatar = iso(`
//   field User.FriendAvatar {
//     image
//   }
// `)(({ data }): ItemCleanupPair<Component<{ size: number }>> => {
//   console.log('creating FriendAvatar');
//   return [
//     ({ size }) => avatarImage(readPromise(data.image), size),
//     () => console.log('destroying FriendAvatar'),
//   ];
// });
export const FriendAvatar = ({
  data,
}: {
  readonly data: { readonly image: PromiseWrapper<string | null> };
}): ItemCleanupPair<Component<{ size: number }>> => {
  log('creating FriendAvatar');
  return [
    ({ size }) => avatarImage(readPromise(data.image), size),
    () => log('destroying FriendAvatar'),
  ];
};

// A friend in two stages. FriendCard renders once the selection set on the friend's record exists, which waits for
// that record, so `name` is there. The name shows next to FriendAvatar in a fixed-size boundary of its own, which shows
// "Loading image..." until the friend's image is loaded.

// export const FriendCard = iso(`
//   field User.FriendCard {
//     name
//     FriendAvatar
//   }
// `)(({ data }): ItemCleanupPair<Component<{ size: number }>> => {
//   console.log('creating FriendCard');
//   return [
//     ({ size }) =>
//       element(
//         'span',
//         { display: 'flex', alignItems: 'center', gap: '8px' },
//         element('span', { width: '40px' }, readPromise(data.name) ?? ''),
//         boundary(
//           { width: '120px', height: `${size}px`, display: 'flex', alignItems: 'center' },
//           'Loading image...',
//           () => data.FriendAvatar({ size }),
//         ),
//       ),
//     () => console.log('destroying FriendCard'),
//   ];
// });
export const FriendCard = ({
  data,
}: {
  readonly data: {
    readonly name: UserCarrier<string | null>;
    readonly FriendAvatar: Component<{ size: number }>;
  };
}): ItemCleanupPair<Component<{ size: number }>> => {
  log('creating FriendCard');
  return [
    ({ size }) =>
      element(
        'span',
        { display: 'flex', alignItems: 'center', gap: '8px' },
        element('span', { width: '40px' }, readPromise(data.name) ?? ''),
        boundary(
          {
            width: '120px',
            height: `${size}px`,
            display: 'flex',
            alignItems: 'center',
          },
          'Loading image...',
          () => data.FriendAvatar({ size }),
        ),
      ),
    () => log('destroying FriendCard'),
  ];
};
