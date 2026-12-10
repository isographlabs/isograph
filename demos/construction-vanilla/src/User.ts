// Mirrors demos/construction/src/User.tsx. The fields that render return a Component (dom.ts), a function that builds a
// DOM element, in place of a React component; the other fields are the same. The entities, and every field on them that
// HomePage's selection reaches except User.friends (friends.ts) and Query.HomePage (HomePage.ts): the iso literals the
// user writes, converted by hand. Each literal sits in a comment directly above the code it turns into; there is no
// compiler and no Babel plugin. There is no schema: every entity and every field, scalars included, is declared in
// these three files. The runtime knows nothing about time or about what fields return. A field declared without `to`
// returns `[value, cleanup]`. A field declared with `to` returns `[{ noSelectionSet, selectionSet }, cleanup]`.
// `noSelectionSet` returns what a reader that wrote no braces under the field gets. `selectionSet` is called once for
// each reader that wrote braces, receives that reader's `read` function, and returns that reader's result. A field on
// User receives the user's JSON as `self`. A field that points to a User record loads something that leads to that
// record, here a PromiseWrapper of the user's JSON, and returns the `selectionSet` function for that type, which hands
// each reader the record once it arrives, and the runtime constructs the fields selected under the field on that record
// the first time a reader reads it. The `selectionSet` functions and the PromiseWrapper helpers are a library
// (promiseHelpers.ts), not the runtime. `log` also writes to the log shown under the app.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  type FieldMap,
  type PromiseWrapper,
  readPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import { boundary, type Component, element } from './dom';
import { log } from './log';
import {
  fetchDisposable,
  fetchImageDisposable,
  mapNullablePromiseWrapper,
  mapPromiseWrapper,
} from './promiseHelpers';

// An entity's backing data is the `self` its fields receive. The user exports the entity's literal as a const; the
// Babel plugin does not add the export. Fields and generated files import that const as a type and write
// `typeof User` for the backing type. There is no second export of a type. The Query record is backed by null, and a
// User record by the user's JSON. Converted by hand, each literal is a declaration with no run-time value, because
// nothing reads the value.
// export const Query = iso(`entity Query`)<null>();
export declare const Query: null;

// export const User = iso(`entity User`)<{ readonly name: string; readonly avatarUrl: string; readonly bestFriendId: string | null; readonly friendIds: ReadonlyArray<string> }>();
export declare const User: {
  readonly name: string;
  readonly avatarUrl: string;
  readonly bestFriendId: string | null;
  readonly friendIds: ReadonlyArray<string>;
};

// A `to User` field loads a PromiseWrapper of the user's JSON, or of null when there is no such user. Its
// `selectionSet` function, from `mapNullablePromiseWrapper`, hands the record to each reader once the wrapper resolves,
// and never hands over null.

// export const user = iso(`
//   field Query.user to User
// `)((): ItemCleanupPair<FieldMap<typeof User>> => {
//   const [wrapper, cancel] = fetchDisposable<typeof User | null>('/user');
//   return [
//     {
//       noSelectionSet: () =>
//         mapPromiseWrapper(wrapper, (record) => record != null),
//       selectionSet: mapNullablePromiseWrapper(wrapper),
//     },
//     cancel,
//   ];
// });
export const user = (): ItemCleanupPair<FieldMap<typeof User>> => {
  const [wrapper, cancel] = fetchDisposable<typeof User | null>('/user');
  return [
    {
      noSelectionSet: () =>
        mapPromiseWrapper(wrapper, (record) => record != null),
      selectionSet: mapNullablePromiseWrapper(wrapper),
    },
    cancel,
  ];
};

// Scalars are fields too. Every field receives `self`, the backing data of the record it sits on.

// export const bestFriendId = iso(`
//   field User.bestFriendId
// `)(
//   ({
//     self,
//   }: {
//     readonly self: typeof User;
//   }): ItemCleanupPair<string | null> => [self.bestFriendId, () => {}],
// );
export const bestFriendId = ({
  self,
}: {
  readonly self: typeof User;
}): ItemCleanupPair<string | null> => [self.bestFriendId, () => {}];

// export const name = iso(`
//   field User.name
// `)(
//   ({ self }: { readonly self: typeof User }): ItemCleanupPair<string> => [
//     self.name,
//     () => {},
//   ],
// );
export const name = ({
  self,
}: {
  readonly self: typeof User;
}): ItemCleanupPair<string> => [self.name, () => {}];

// export const avatarUrl = iso(`
//   field User.avatarUrl
// `)(
//   ({ self }: { readonly self: typeof User }): ItemCleanupPair<string> => [
//     self.avatarUrl,
//     () => {},
//   ],
// );
export const avatarUrl = ({
  self,
}: {
  readonly self: typeof User;
}): ItemCleanupPair<string> => [self.avatarUrl, () => {}];

// The same type of value as `user`, so the same `selectionSet` function.

// export const bestFriend = iso(`
//   field User.bestFriend to User {
//     bestFriendId
//   }
// `)(({
//   data,
// }: {
//   readonly data: { readonly bestFriendId: string | null };
// }): ItemCleanupPair<FieldMap<typeof User>> => {
//   if (data.bestFriendId == null) {
//     return [
//       {
//         noSelectionSet: () => wrapResolvedValue(false),
//         selectionSet: mapNullablePromiseWrapper(
//           wrapResolvedValue<typeof User | null>(null),
//         ),
//       },
//       () => {},
//     ];
//   }
//   const [wrapper, cancel] = fetchDisposable<typeof User | null>(
//     `/users/${data.bestFriendId}`,
//   );
//   return [
//     {
//       noSelectionSet: () =>
//         mapPromiseWrapper(wrapper, (record) => record != null),
//       selectionSet: mapNullablePromiseWrapper(wrapper),
//     },
//     cancel,
//   ];
// });
export const bestFriend = ({
  data,
}: {
  readonly data: { readonly bestFriendId: string | null };
}): ItemCleanupPair<FieldMap<typeof User>> => {
  if (data.bestFriendId == null) {
    return [
      {
        noSelectionSet: () => wrapResolvedValue(false),
        selectionSet: mapNullablePromiseWrapper(
          wrapResolvedValue<typeof User | null>(null),
        ),
      },
      () => {},
    ];
  }
  const [wrapper, cancel] = fetchDisposable<typeof User | null>(
    `/users/${data.bestFriendId}`,
  );
  return [
    {
      noSelectionSet: () =>
        mapPromiseWrapper(wrapper, (record) => record != null),
      selectionSet: mapNullablePromiseWrapper(wrapper),
    },
    cancel,
  ];
};

/** An `img` of `url`, `size` pixels wide. */
function avatarImage(url: string, size: number): HTMLElement {
  const image = element('img', {});
  image.src = url;
  image.width = size;
  return image;
}

// No `to`: Avatar's value is opaque to Isograph (here a Component<{ size: number }>, a function that builds an
// element), so the field returns it directly.

// export const Avatar = iso(`
//   field User.Avatar {
//     avatarUrl
//   }
// `)(({
//   data,
// }: {
//   readonly data: { readonly avatarUrl: string };
// }): ItemCleanupPair<Component<{ size: number }>> => {
//   log('creating Avatar');
//   return [
//     ({ size }) => avatarImage(data.avatarUrl, size),
//     () => log('destroying Avatar'),
//   ];
// });
export const Avatar = ({
  data,
}: {
  readonly data: { readonly avatarUrl: string };
}): ItemCleanupPair<Component<{ size: number }>> => {
  log('creating Avatar');
  return [
    ({ size }) => avatarImage(data.avatarUrl, size),
    () => log('destroying Avatar'),
  ];
};

// The field loads a PromiseWrapper of the image's URL, which resolves once the image is loaded, and returns that
// wrapper.

// export const image = iso(`
//   field User.image {
//     avatarUrl
//   }
// `)(({
//   data,
// }: {
//   readonly data: { readonly avatarUrl: string };
// }): ItemCleanupPair<PromiseWrapper<string>> => {
//   const [wrapper, cancel] = fetchImageDisposable(data.avatarUrl);
//   return [wrapper, cancel];
// });
export const image = ({
  data,
}: {
  readonly data: { readonly avatarUrl: string };
}): ItemCleanupPair<PromiseWrapper<string>> => {
  const [wrapper, cancel] = fetchImageDisposable(data.avatarUrl);
  return [wrapper, cancel];
};

// Avatar renders as soon as the URL exists; FriendAvatar waits until the image is loaded.

// export const FriendAvatar = iso(`
//   field User.FriendAvatar {
//     image
//   }
// `)(({
//   data,
// }: {
//   readonly data: { readonly image: PromiseWrapper<string> };
// }): ItemCleanupPair<Component<{ size: number }>> => {
//   log('creating FriendAvatar');
//   return [
//     ({ size }) => avatarImage(readPromise(data.image), size),
//     () => log('destroying FriendAvatar'),
//   ];
// });
export const FriendAvatar = ({
  data,
}: {
  readonly data: { readonly image: PromiseWrapper<string> };
}): ItemCleanupPair<Component<{ size: number }>> => {
  log('creating FriendAvatar');
  return [
    ({ size }) => avatarImage(readPromise(data.image), size),
    () => log('destroying FriendAvatar'),
  ];
};

// A friend in two stages. FriendCard is constructed once the friend's record exists, so `name` is there. The name shows
// next to FriendAvatar in a fixed-size boundary of its own, which shows "Loading image..." until the friend's image is
// loaded.

// export const FriendCard = iso(`
//   field User.FriendCard {
//     name
//     FriendAvatar
//   }
// `)(({
//   data,
// }: {
//   readonly data: {
//     readonly name: string;
//     readonly FriendAvatar: Component<{ size: number }>;
//   };
// }): ItemCleanupPair<Component<{ size: number }>> => {
//   log('creating FriendCard');
//   return [
//     ({ size }) =>
//       element(
//         'span',
//         { display: 'flex', alignItems: 'center', gap: '8px' },
//         element('span', { width: '40px' }, data.name),
//         boundary(
//           {
//             width: '120px',
//             height: `${size}px`,
//             display: 'flex',
//             alignItems: 'center',
//           },
//           'Loading image...',
//           () => data.FriendAvatar({ size }),
//         ),
//       ),
//     () => log('destroying FriendCard'),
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
    ({ size }) =>
      element(
        'span',
        { display: 'flex', alignItems: 'center', gap: '8px' },
        element('span', { width: '40px' }, data.name),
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
