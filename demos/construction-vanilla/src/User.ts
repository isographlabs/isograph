// Mirrors demos/construction/src/User.tsx. The fields that render return a Component (dom.ts), a function that builds a
// DOM element, in place of a React component; the other fields are the same.
// The entities, and every field on them that HomePage's selection reaches except User.friends (friends.ts) and
// Query.HomePage (HomePage.ts): the iso literals the user writes, converted by hand. Each literal sits in a comment
// directly above the code it turns into; there is no compiler and no Babel plugin. There is no schema: every entity and
// every field, scalars included, is declared in these three files. The runtime knows nothing about time or about what
// fields return. A field returns `[map, cleanup]`. `map` receives the field's readers and returns one result per
// reader. A field on User receives the user's JSON as `self`. A field that points to a User record loads something that
// leads to that record, here a PromiseWrapper of the user's JSON, and returns the map for that type. The map hands each
// reader the record once it arrives, and the runtime constructs the fields selected under the field on that record the
// first time a reader reads it. The maps and the PromiseWrapper helpers are a library (promiseHelpers.ts), not the
// runtime. `log` also writes to the log shown under the app.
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
  applyDirectly,
  fetchDisposable,
  fetchImageDisposable,
  mapNonNullablePromiseWrapper,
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

// A `to User` field loads a PromiseWrapper of the user's JSON, or of null when there is no such user. Its map,
// `mapNullablePromiseWrapper`, hands the record to each reader once the wrapper resolves, and never hands over null.

// export const user = iso(`
//   field Query.user to User
// `)((): ItemCleanupPair<FieldMap<typeof User>> => {
//   const [wrapper, cancel] = fetchDisposable<typeof User | null>('/user');
//   return [
//     mapNullablePromiseWrapper(
//       mapPromiseWrapper(wrapper, (record) => record != null),
//       wrapper,
//     ),
//     cancel,
//   ];
// });
export const user = (): ItemCleanupPair<FieldMap<typeof User>> => {
  const [wrapper, cancel] = fetchDisposable<typeof User | null>('/user');
  return [
    mapNullablePromiseWrapper(
      mapPromiseWrapper(wrapper, (record) => record != null),
      wrapper,
    ),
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
//   }): ItemCleanupPair<FieldMap<string | null>> => [
//     applyDirectly(self.bestFriendId, self.bestFriendId),
//     () => {},
//   ],
// );
export const bestFriendId = ({
  self,
}: {
  readonly self: typeof User;
}): ItemCleanupPair<FieldMap<string | null>> => [
  applyDirectly(self.bestFriendId, self.bestFriendId),
  () => {},
];

// export const name = iso(`
//   field User.name
// `)(
//   ({
//     self,
//   }: {
//     readonly self: typeof User;
//   }): ItemCleanupPair<FieldMap<string>> => [
//     applyDirectly(self.name, self.name),
//     () => {},
//   ],
// );
export const name = ({
  self,
}: {
  readonly self: typeof User;
}): ItemCleanupPair<FieldMap<string>> => [
  applyDirectly(self.name, self.name),
  () => {},
];

// export const avatarUrl = iso(`
//   field User.avatarUrl
// `)(
//   ({
//     self,
//   }: {
//     readonly self: typeof User;
//   }): ItemCleanupPair<FieldMap<string>> => [
//     applyDirectly(self.avatarUrl, self.avatarUrl),
//     () => {},
//   ],
// );
export const avatarUrl = ({
  self,
}: {
  readonly self: typeof User;
}): ItemCleanupPair<FieldMap<string>> => [
  applyDirectly(self.avatarUrl, self.avatarUrl),
  () => {},
];

// The same type of value as `user`, so the same map.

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
//       mapNullablePromiseWrapper(
//         wrapResolvedValue(false),
//         wrapResolvedValue<typeof User | null>(null),
//       ),
//       () => {},
//     ];
//   }
//   const [wrapper, cancel] = fetchDisposable<typeof User | null>(
//     `/users/${data.bestFriendId}`,
//   );
//   return [
//     mapNullablePromiseWrapper(
//       mapPromiseWrapper(wrapper, (record) => record != null),
//       wrapper,
//     ),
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
      mapNullablePromiseWrapper(
        wrapResolvedValue(false),
        wrapResolvedValue<typeof User | null>(null),
      ),
      () => {},
    ];
  }
  const [wrapper, cancel] = fetchDisposable<typeof User | null>(
    `/users/${data.bestFriendId}`,
  );
  return [
    mapNullablePromiseWrapper(
      mapPromiseWrapper(wrapper, (record) => record != null),
      wrapper,
    ),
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
// element), so its map is `applyDirectly`.

// export const Avatar = iso(`
//   field User.Avatar {
//     avatarUrl
//   }
// `)(({
//   data,
// }: {
//   readonly data: { readonly avatarUrl: string };
// }): ItemCleanupPair<FieldMap<Component<{ size: number }>>> => {
//   log('creating Avatar');
//   const value: Component<{ size: number }> = ({ size }) =>
//     avatarImage(data.avatarUrl, size);
//   return [applyDirectly(value, value), () => log('destroying Avatar')];
// });
export const Avatar = ({
  data,
}: {
  readonly data: { readonly avatarUrl: string };
}): ItemCleanupPair<FieldMap<Component<{ size: number }>>> => {
  log('creating Avatar');
  const value: Component<{ size: number }> = ({ size }) =>
    avatarImage(data.avatarUrl, size);
  return [applyDirectly(value, value), () => log('destroying Avatar')];
};

// The field loads a PromiseWrapper of the image's URL, which resolves once the image is loaded. Its map is
// `mapNonNullablePromiseWrapper`, the map of a PromiseWrapper that is never null.

// export const image = iso(`
//   field User.image {
//     avatarUrl
//   }
// `)(({
//   data,
// }: {
//   readonly data: { readonly avatarUrl: string };
// }): ItemCleanupPair<FieldMap<string>> => {
//   const [wrapper, cancel] = fetchImageDisposable(data.avatarUrl);
//   return [mapNonNullablePromiseWrapper(wrapper, wrapper), cancel];
// });
export const image = ({
  data,
}: {
  readonly data: { readonly avatarUrl: string };
}): ItemCleanupPair<FieldMap<string>> => {
  const [wrapper, cancel] = fetchImageDisposable(data.avatarUrl);
  return [mapNonNullablePromiseWrapper(wrapper, wrapper), cancel];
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
// }): ItemCleanupPair<FieldMap<Component<{ size: number }>>> => {
//   log('creating FriendAvatar');
//   const value: Component<{ size: number }> = ({ size }) =>
//     avatarImage(readPromise(data.image), size);
//   return [applyDirectly(value, value), () => log('destroying FriendAvatar')];
// });
export const FriendAvatar = ({
  data,
}: {
  readonly data: { readonly image: PromiseWrapper<string> };
}): ItemCleanupPair<FieldMap<Component<{ size: number }>>> => {
  log('creating FriendAvatar');
  const value: Component<{ size: number }> = ({ size }) =>
    avatarImage(readPromise(data.image), size);
  return [applyDirectly(value, value), () => log('destroying FriendAvatar')];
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
// }): ItemCleanupPair<FieldMap<Component<{ size: number }>>> => {
//   log('creating FriendCard');
//   const value: Component<{ size: number }> = ({ size }) =>
//     element(
//       'span',
//       { display: 'flex', alignItems: 'center', gap: '8px' },
//       element('span', { width: '40px' }, data.name),
//       boundary(
//         {
//           width: '120px',
//           height: `${size}px`,
//           display: 'flex',
//           alignItems: 'center',
//         },
//         'Loading image...',
//         () => data.FriendAvatar({ size }),
//       ),
//     );
//   return [applyDirectly(value, value), () => log('destroying FriendCard')];
// });
export const FriendCard = ({
  data,
}: {
  readonly data: {
    readonly name: string;
    readonly FriendAvatar: Component<{ size: number }>;
  };
}): ItemCleanupPair<FieldMap<Component<{ size: number }>>> => {
  log('creating FriendCard');
  const value: Component<{ size: number }> = ({ size }) =>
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
    );
  return [applyDirectly(value, value), () => log('destroying FriendCard')];
};
