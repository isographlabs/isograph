// Mirrors demos/construction/src/User.tsx. The fields that render return a Component (dom.ts), a function that builds a
// DOM element, in place of a React component; the other fields are the same. The entities, and every field on them that
// HomePage's selection reaches except User.friends (friends.ts) and Query.HomePage (HomePage.ts): the iso literals the
// user writes, converted by hand. Each literal sits in a comment directly above the code it turns into; there is no
// compiler and no Babel plugin. There is no schema: every entity and every field, scalars included, is declared in
// these three files. The runtime knows nothing about time or about what fields return. A field declared without `to`
// returns its value. A field declared with `to` returns `{ noSelectionSet, mergedSelectionSet, readerSelectionSet }`. A
// field declared `@disposable` returns a pair of that and a cleanup, and a field without the directive has no cleanup.
// `noSelectionSet` returns what a reader that wrote no braces under the field gets. `mergedSelectionSet` is called once
// when some reader wrote braces under the field. It receives `constructRecord`, which constructs the fields selected on
// one record and returns them with their cleanup, calls it once on each record the field leads to, and returns the
// results in the field's own structure with one cleanup for them. `readerSelectionSet` is called once for each reader
// that wrote braces, with what `mergedSelectionSet` returned and that reader's `read` function, and returns that
// reader's result. A field on User receives the user's JSON as `self`. A field that points to a User record loads
// something that leads to that record, here a PromiseWrapper of the user's JSON, and returns the `mergedSelectionSet`
// and `readerSelectionSet` functions for that type. The fields selected under the field are constructed on that record
// once it arrives. The `mergedSelectionSet` and `readerSelectionSet` functions and the PromiseWrapper helpers are a
// library (promiseHelpers.ts), not the runtime. `log` also writes to the log shown under the app.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  type ConstructedField,
  type PromiseWrapper,
  readPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import { boundary, type Component, element } from './dom';
import { log } from './log';
import {
  fetchDisposable,
  fetchImageDisposable,
  mergedSelectionSetOfNullablePromiseWrapper,
  readerSelectionSetOfNullablePromiseWrapper,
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
// `mergedSelectionSet` function, from `mergedSelectionSetOfNullablePromiseWrapper`, constructs the fields on the record
// once the wrapper resolves, and constructs nothing when the record is null.

// export const user = iso(`
//   field Query.user to User @disposable
// `)((): ItemCleanupPair<ConstructedField<typeof User>> => {
//   const [wrapper, cancel] = fetchDisposable<typeof User | null>('/user');
//   return [
//     {
//       noSelectionSet: () =>
//         mapPromiseWrapper(wrapper, (record) => record != null),
//       mergedSelectionSet: mergedSelectionSetOfNullablePromiseWrapper(wrapper),
//       readerSelectionSet: readerSelectionSetOfNullablePromiseWrapper,
//     },
//     cancel,
//   ];
// });
export const user = (): ItemCleanupPair<ConstructedField<typeof User>> => {
  const [wrapper, cancel] = fetchDisposable<typeof User | null>('/user');
  return [
    {
      noSelectionSet: () =>
        mapPromiseWrapper(wrapper, (record) => record != null),
      mergedSelectionSet: mergedSelectionSetOfNullablePromiseWrapper(wrapper),
      readerSelectionSet: readerSelectionSetOfNullablePromiseWrapper,
    },
    cancel,
  ];
};

// Scalars are fields too. Every field receives `self`, the backing data of the record it sits on.

// export const bestFriendId = iso(`
//   field User.bestFriendId
// `)(
//   ({ self }: { readonly self: typeof User }): string | null =>
//     self.bestFriendId,
// );
export const bestFriendId = ({
  self,
}: {
  readonly self: typeof User;
}): string | null => self.bestFriendId;

// export const name = iso(`
//   field User.name
// `)(({ self }: { readonly self: typeof User }): string => self.name);
export const name = ({ self }: { readonly self: typeof User }): string =>
  self.name;

// export const avatarUrl = iso(`
//   field User.avatarUrl
// `)(({ self }: { readonly self: typeof User }): string => self.avatarUrl);
export const avatarUrl = ({ self }: { readonly self: typeof User }): string =>
  self.avatarUrl;

// The same type of value as `user`, so the same `mergedSelectionSet` and `readerSelectionSet` functions.

// export const bestFriend = iso(`
//   field User.bestFriend to User @disposable {
//     bestFriendId
//   }
// `)(({
//   data,
// }: {
//   readonly data: { readonly bestFriendId: string | null };
// }): ItemCleanupPair<ConstructedField<typeof User>> => {
//   if (data.bestFriendId == null) {
//     return [
//       {
//         noSelectionSet: () => wrapResolvedValue(false),
//         mergedSelectionSet: mergedSelectionSetOfNullablePromiseWrapper(
//           wrapResolvedValue<typeof User | null>(null),
//         ),
//         readerSelectionSet: readerSelectionSetOfNullablePromiseWrapper,
//       },
//       function cleanup() {},
//     ];
//   }
//   const [wrapper, cancel] = fetchDisposable<typeof User | null>(
//     `/users/${data.bestFriendId}`,
//   );
//   return [
//     {
//       noSelectionSet: () =>
//         mapPromiseWrapper(wrapper, (record) => record != null),
//       mergedSelectionSet: mergedSelectionSetOfNullablePromiseWrapper(wrapper),
//       readerSelectionSet: readerSelectionSetOfNullablePromiseWrapper,
//     },
//     cancel,
//   ];
// });
export const bestFriend = ({
  data,
}: {
  readonly data: { readonly bestFriendId: string | null };
}): ItemCleanupPair<ConstructedField<typeof User>> => {
  if (data.bestFriendId == null) {
    return [
      {
        noSelectionSet: () => wrapResolvedValue(false),
        mergedSelectionSet: mergedSelectionSetOfNullablePromiseWrapper(
          wrapResolvedValue<typeof User | null>(null),
        ),
        readerSelectionSet: readerSelectionSetOfNullablePromiseWrapper,
      },
      function cleanup() {},
    ];
  }
  const [wrapper, cancel] = fetchDisposable<typeof User | null>(
    `/users/${data.bestFriendId}`,
  );
  return [
    {
      noSelectionSet: () =>
        mapPromiseWrapper(wrapper, (record) => record != null),
      mergedSelectionSet: mergedSelectionSetOfNullablePromiseWrapper(wrapper),
      readerSelectionSet: readerSelectionSetOfNullablePromiseWrapper,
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
// }): Component<{ size: number }> => {
//   log('creating Avatar');
//   return function AvatarComponent({ size }) {
//     return avatarImage(data.avatarUrl, size);
//   };
// });
export const Avatar = ({
  data,
}: {
  readonly data: { readonly avatarUrl: string };
}): Component<{ size: number }> => {
  log('creating Avatar');
  return function AvatarComponent({ size }) {
    return avatarImage(data.avatarUrl, size);
  };
};

// The field loads a PromiseWrapper of the image's URL, which resolves once the image is loaded, and returns that
// wrapper.

// export const image = iso(`
//   field User.image @disposable {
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
// }): Component<{ size: number }> => {
//   log('creating FriendAvatar');
//   return function FriendAvatarComponent({ size }) {
//     return avatarImage(readPromise(data.image), size);
//   };
// });
export const FriendAvatar = ({
  data,
}: {
  readonly data: { readonly image: PromiseWrapper<string> };
}): Component<{ size: number }> => {
  log('creating FriendAvatar');
  return function FriendAvatarComponent({ size }) {
    return avatarImage(readPromise(data.image), size);
  };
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
// }): Component<{ size: number }> => {
//   log('creating FriendCard');
//   return function FriendCardComponent({ size }) {
//     return element(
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
//         function render() {
//           return data.FriendAvatar({ size });
//         },
//       ),
//     );
//   };
// });
export const FriendCard = ({
  data,
}: {
  readonly data: {
    readonly name: string;
    readonly FriendAvatar: Component<{ size: number }>;
  };
}): Component<{ size: number }> => {
  log('creating FriendCard');
  return function FriendCardComponent({ size }) {
    return element(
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
        function render() {
          return data.FriendAvatar({ size });
        },
      ),
    );
  };
};
