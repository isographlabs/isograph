// Every iso literal the user writes for HomePage, converted by hand. Each literal sits in a comment directly above the
// code it turns into; there is no compiler and no Babel plugin. There is no schema: every entity and every field,
// scalars included, is declared here. The runtime knows nothing about time: a User record's backing data is a
// PromiseWrapper, and each field decides what to do with that. The PromiseWrapper helpers are a library, not the
// runtime. The literals' `console.log` calls become `log`, which also writes to the log shown under the app.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  type PromiseWrapper,
  readPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import { Suspense } from 'react';
import type { Component } from './component';
import { log } from './log';
import {
  chainDisposable,
  fetchDisposable,
  mapPromiseWrapper,
} from './promiseHelpers';

type UserJson = {
  readonly avatarUrl: string;
  readonly bestFriendId: string | null;
};

// Entities, with the type of the data that backs each record. `entity` declarations are not supported, so each entity
// is a type alias for its backing data. Query is the root entity; its one record is the load plan's root node, whose
// value is null.

// iso(`entity Query`)<null>();
export type Query = null;

// iso(`entity User`)<PromiseWrapper<UserJson | null>>();
export type User = PromiseWrapper<UserJson | null>;

// A `to User` field's value is the data backing a User record. Nested selections sit on that record.

// export const user = iso(`
//   field Query.user to User
// `)((): ItemCleanupPair<PromiseWrapper<UserJson | null>> => fetchDisposable('/user'));
export const user = (): ItemCleanupPair<PromiseWrapper<UserJson | null>> =>
  fetchDisposable('/user');

// Scalars are fields too. Every field receives `self`, the backing data of the record it sits on.

// export const bestFriendId = iso(`
//   field User.bestFriendId
// `)(({ self }): ItemCleanupPair<PromiseWrapper<string | null>> => [mapPromiseWrapper(self, (u) => u?.bestFriendId ?? null), () => {}]);
export const bestFriendId = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<PromiseWrapper<string | null>> => [
  mapPromiseWrapper(self, (u) => u?.bestFriendId ?? null),
  () => {},
];

// export const avatarUrl = iso(`
//   field User.avatarUrl
// `)(({ self }): ItemCleanupPair<PromiseWrapper<string | null>> => [mapPromiseWrapper(self, (u) => u?.avatarUrl ?? null), () => {}]);
export const avatarUrl = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<PromiseWrapper<string | null>> => [
  mapPromiseWrapper(self, (u) => u?.avatarUrl ?? null),
  () => {},
];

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
  readonly data: { readonly bestFriendId: PromiseWrapper<string | null> };
}): ItemCleanupPair<PromiseWrapper<UserJson | null>> =>
  chainDisposable(data.bestFriendId, (id) =>
    id == null
      ? [wrapResolvedValue(null), () => {}]
      : fetchDisposable(`/users/${id}`),
  );

// No `to`: Avatar's value is opaque to Isograph (here a Component<{ size: number }>). Rendering only reads: readPromise
// suspends until the URL exists.

// export const Avatar = iso(`
//   field User.Avatar {
//     avatarUrl
//   }
// `)(({ data }): ItemCleanupPair<Component<{ size: number }>> => {
//   console.log('creating Avatar');
//   return [
//     ({ size }) => {
//       const url = readPromise(data.avatarUrl);
//       return url === null ? null : <img src={url} width={size} />;
//     },
//     () => console.log('destroying Avatar'),
//   ];
// });
export const Avatar = ({
  data,
}: {
  readonly data: { readonly avatarUrl: PromiseWrapper<string | null> };
}): ItemCleanupPair<Component<{ size: number }>> => {
  log('creating Avatar');
  return [
    ({ size }) => {
      const url = readPromise(data.avatarUrl);
      return url == null ? null : <img src={url} width={size} />;
    },
    () => log('destroying Avatar'),
  ];
};

// data.user.Avatar and data.user.bestFriend.Avatar are Avatar's values, one per record. Each suspends inside its own
// boundary, so each step of the waterfall is visible.

// export const HomePage = iso(`
//   field Query.HomePage {
//     user { Avatar bestFriend { Avatar } }
//   }
// `)(({ data }): ItemCleanupPair<Component<{}>> => {
//   console.log('creating HomePage');
//   return [
//     () => (
//       <main>
//         <Suspense fallback={<p>Loading user...</p>}><data.user.Avatar size={48} /></Suspense>
//         <Suspense fallback={<p>Loading best friend...</p>}><data.user.bestFriend.Avatar size={32} /></Suspense>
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
      readonly bestFriend: { readonly Avatar: Component<{ size: number }> };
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
        <Suspense fallback={<p>Loading best friend...</p>}>
          <data.user.bestFriend.Avatar size={32} />
        </Suspense>
      </main>
    ),
    () => log('destroying HomePage'),
  ];
};
