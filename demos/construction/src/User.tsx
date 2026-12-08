// The entities, and every field on them that HomePage's selection reaches except User.friends (friends.tsx) and
// Query.HomePage (HomePage.tsx): the iso literals the user writes, converted by hand. Each literal sits in a comment
// directly above the code it turns into; there is no compiler and no Babel plugin. There is no schema: every entity and
// every field, scalars included, is declared in these three files. The runtime knows nothing about time or about what
// fields return. A field on User receives the user's JSON as `self`; a field that points to a User record decides when
// that record exists, and only then loads the selection set written under it, through `getSelectionSet`. The
// PromiseWrapper helpers are a library, not the runtime. The literals' `console.log` calls become `log`, which also
// writes to the log shown under the app.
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
  fetchImageDisposable,
} from './promiseHelpers';

// A User record's backing data, the `self` its fields receive, is the user's JSON.
// iso(`entity Query`)<null>()
// iso(`entity User`)<UserJson>()
export type User = {
  readonly name: string;
  readonly avatarUrl: string;
  readonly bestFriendId: string | null;
  readonly friendIds: ReadonlyArray<string>;
};

// A `to User` field's value holds the selection set written under it, once the user's record exists.

// export const user = iso(`
//   field Query.user to User
// `)(({ getSelectionSet }) => {
//   const [response, cancel] = fetchDisposable('/user');
//   const [value, dispose] = chainDisposable(response, (json) => {
//     if (json === null) return [wrapResolvedValue(null), () => {}];
//     const [selectionSet, cleanup] = getSelectionSet(json);
//     return [wrapResolvedValue(selectionSet), cleanup];
//   });
//   return [value, () => { dispose(); cancel(); }];
// });
export const user = <T extends object>({
  getSelectionSet,
}: {
  readonly getSelectionSet: (record: User) => ItemCleanupPair<T>;
}): ItemCleanupPair<PromiseWrapper<T | null>> => {
  const [response, cancel] = fetchDisposable<User | null>('/user');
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
};

// Scalars are fields too. Every field receives `self`, the backing data of the record it sits on.

// export const bestFriendId = iso(`
//   field User.bestFriendId
// `)(({ self }) => [self.bestFriendId, () => {}]);
export const bestFriendId = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<string | null> => [self.bestFriendId, () => {}];

// export const name = iso(`
//   field User.name
// `)(({ self }) => [self.name, () => {}]);
export const name = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<string> => [self.name, () => {}];

// export const avatarUrl = iso(`
//   field User.avatarUrl
// `)(({ self }) => [self.avatarUrl, () => {}]);
export const avatarUrl = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<string> => [self.avatarUrl, () => {}];

// export const bestFriend = iso(`
//   field User.bestFriend to User {
//     bestFriendId
//   }
// `)(({ data, getSelectionSet }) => {
//   if (data.bestFriendId === null) return [wrapResolvedValue(null), () => {}];
//   const [response, cancel] = fetchDisposable(`/users/${data.bestFriendId}`);
//   const [value, dispose] = chainDisposable(response, (json) => {
//     if (json === null) return [wrapResolvedValue(null), () => {}];
//     const [selectionSet, cleanup] = getSelectionSet(json);
//     return [wrapResolvedValue(selectionSet), cleanup];
//   });
//   return [value, () => { dispose(); cancel(); }];
// });
export const bestFriend = <T extends object>({
  data,
  getSelectionSet,
}: {
  readonly data: { readonly bestFriendId: string | null };
  readonly getSelectionSet: (record: User) => ItemCleanupPair<T>;
}): ItemCleanupPair<PromiseWrapper<T | null>> => {
  if (data.bestFriendId == null) {
    return [wrapResolvedValue(null), () => {}];
  }
  const [response, cancel] = fetchDisposable<User | null>(
    `/users/${data.bestFriendId}`,
  );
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
};

// No `to`: Avatar's value is opaque to Isograph (here a Component<{ size: number }>).

// export const Avatar = iso(`
//   field User.Avatar {
//     avatarUrl
//   }
// `)(({ data }): ItemCleanupPair<Component<{ size: number }>> => {
//   console.log('creating Avatar');
//   return [
//     ({ size }) => <img src={data.avatarUrl} width={size} />,
//     () => console.log('destroying Avatar'),
//   ];
// });
export const Avatar = ({
  data,
}: {
  readonly data: { readonly avatarUrl: string };
}): ItemCleanupPair<Component<{ size: number }>> => {
  log('creating Avatar');
  return [
    ({ size }) => <img src={data.avatarUrl} width={size} />,
    () => log('destroying Avatar'),
  ];
};

// The value is the image's URL, which resolves once the image is loaded.

// export const image = iso(`
//   field User.image {
//     avatarUrl
//   }
// `)(({ data }) => fetchImageDisposable(data.avatarUrl));
export const image = ({
  data,
}: {
  readonly data: { readonly avatarUrl: string };
}): ItemCleanupPair<PromiseWrapper<string>> =>
  fetchImageDisposable(data.avatarUrl);

// Avatar renders as soon as the URL exists; FriendAvatar waits until the image is loaded.

// export const FriendAvatar = iso(`
//   field User.FriendAvatar {
//     image
//   }
// `)(({ data }): ItemCleanupPair<Component<{ size: number }>> => {
//   console.log('creating FriendAvatar');
//   return [
//     ({ size }) => <img src={readPromise(data.image)} width={size} />,
//     () => console.log('destroying FriendAvatar'),
//   ];
// });
export const FriendAvatar = ({
  data,
}: {
  readonly data: { readonly image: PromiseWrapper<string> };
}): ItemCleanupPair<Component<{ size: number }>> => {
  log('creating FriendAvatar');
  return [
    ({ size }) => <img src={readPromise(data.image)} width={size} />,
    () => log('destroying FriendAvatar'),
  ];
};

// A friend in two stages. FriendCard is constructed once the friend's record exists, so `name` is there. The name shows
// next to FriendAvatar in a boundary of its own, which suspends until the friend's image is loaded.

// export const FriendCard = iso(`
//   field User.FriendCard {
//     name
//     FriendAvatar
//   }
// `)(({ data }): ItemCleanupPair<Component<{ size: number }>> => {
//   console.log('creating FriendCard');
//   return [
//     ({ size }) => (
//       <span style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
//         <span style={{ width: 40 }}>{data.name}</span>
//         <span style={{ width: 120, height: size, display: 'flex', alignItems: 'center' }}>
//           <Suspense fallback="Loading image..."><data.FriendAvatar size={size} /></Suspense>
//         </span>
//       </span>
//     ),
//     () => console.log('destroying FriendCard'),
//   ];
// });
export const FriendCard = ({
  data,
}: {
  readonly data: {
    readonly name: string;
    readonly FriendAvatar: Component<{ size: number }>;
  };
}): ItemCleanupPair<Component<{ size: number }>> => {
  log('creating FriendCard');
  return [
    ({ size }) => (
      <span style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
        <span style={{ width: 40 }}>{data.name}</span>
        <span
          style={{
            width: 120,
            height: size,
            display: 'flex',
            alignItems: 'center',
          }}
        >
          <Suspense fallback="Loading image...">
            <data.FriendAvatar size={size} />
          </Suspense>
        </span>
      </span>
    ),
    () => log('destroying FriendCard'),
  ];
};
