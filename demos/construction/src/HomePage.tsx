// Query.HomePage and every entity and field its selection reaches, written in the { value, map } design: the iso
// literals the user writes, converted by hand. Each literal sits in a comment directly above the code it turns into;
// there is no compiler and no Babel plugin, and there is no schema: every entity and every field, scalars included, is
// declared here. The load plan's types are declared here too. The runtime does not implement this design yet, so
// nothing runs this file's plan; App says so.
//
// A field returns `[{ value, map }, cleanup]`. Construction runs once per record, arguments and `data`, and owns the
// cleanup. For each use site that writes braces after the field, the runtime calls `map(value, getSelectionSet)` and
// the reader gets the result; a use site without braces gets `value`. `getSelectionSet(record)` runs the braces written
// at that use site on `record`. `map` returns no cleanup. `map` must not mutate `value`, which every use site shares.
// The maps are a library, not the runtime: each belongs to the type of a value, not to a field. A field receives
// `{ data, parameters, self }`: its own braces' value, its arguments, and the backing data of its record.
import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import {
  type Args,
  type PromiseWrapper,
  readPromise,
  type SelectionName,
  wrapResolvedValue,
} from '@isograph/runtime';
import { Suspense } from 'react';
import type { Component } from './component';
import { log } from './log';
import { fetchDisposable, mapPromiseWrapper } from './promiseHelpers';

/**
 * What a field constructs: its value, and how a selection set written under the field at a use site applies to that
 * value. `R` is the record type that `getSelectionSet` runs on. The result of `map` depends on `T`, which TypeScript
 * cannot name per `map`, so it is `unknown`; each reader's `data` type states it.
 */
export type Mappable<V, R> = {
  readonly value: V;
  readonly map: <T>(value: V, getSelectionSet: (record: R) => T) => unknown;
};

/** The map of a value that is itself the record: `name {}` gives `{}`, and `HomePage {}` gives `{}`. */
export const applyDirectly = <V, T>(
  value: V,
  getSelectionSet: (record: V) => T,
): T => getSelectionSet(value);

/** The map of a wrapper of a nullable record: the selection set runs on the record once it resolves, unless it is null. */
export const mapNullablePromiseWrapper = <R, T>(
  wrapper: PromiseWrapper<R | null>,
  getSelectionSet: (record: R) => T,
): PromiseWrapper<T | null> =>
  mapPromiseWrapper(wrapper, (record) =>
    record == null ? null : getSelectionSet(record),
  );

/** The map of an array of wrappers of nullable records: `mapNullablePromiseWrapper` on each element. */
export const mapNullablePromiseWrappers = <R, T>(
  wrappers: ReadonlyArray<PromiseWrapper<R | null>>,
  getSelectionSet: (record: R) => T,
): ReadonlyArray<PromiseWrapper<T | null>> =>
  wrappers.map((wrapper) =>
    mapNullablePromiseWrapper(wrapper, getSelectionSet),
  );

/** A load plan: each array is one run on one record, constructed from start to finish. */
export type LoadPlan = ReadonlyArray<LoadPlanNode>;

export type LoadPlanNode = FieldNode | SelectionSetNode;

/** Constructs a field. It carries no selection set: the selection sets written under the field are on `selects`. */
export type FieldNode = {
  readonly kind: 'Field';
  /** Called when the node is constructed, not when the load plan's module is evaluated. */
  readonly field: () => FieldFn;
  readonly args: Args;
  /** The index of the field's own selection set, whose value becomes `data`. `null` when the field's literal has no braces. */
  readonly data: number | null;
};

/** Builds an object from earlier nodes' values. */
export type SelectionSetNode = {
  readonly kind: 'SelectionSet';
  readonly selects: Selects;
};

/**
 * For each alias, the node whose value is inserted, and the selection set written under it at this use site. With
 * `selectionSet: null` (`name`), the object gets the node's `value`; otherwise (`name {}`), it gets
 * `map(value, getSelectionSet)`.
 */
export type Selects = {
  readonly [alias: SelectionName]: {
    readonly node: number;
    readonly selectionSet: LoadPlan | null;
  };
};

/** A field's function. Any value and any map: the runtime passes `value` through and calls `map` without reading either. */
export type FieldFn = (input: never) => ItemCleanupPair<{
  readonly value: unknown;
  readonly map: (value: never, getSelectionSet: never) => unknown;
}>;

// A User record's backing data, the `self` its fields receive, is the user's JSON.
// iso(`entity Query`)<null>()
// iso(`entity User`)<User>()
export type User = {
  readonly name: string;
  readonly position: string;
  readonly email: string;
  readonly bestFriendId: string | null;
  readonly friendIds: ReadonlyArray<string>;
};

// The pointer from the Query record to the signed-in user. It tests a nullable pointer: `/user` can answer null, and the
// value then resolves to null, on which `map` runs no selection set. Construction fetches once; HomePage's braces under
// `user` are applied by `map`.
// export const user = iso(`
//   field Query.user to User
// `)((): ItemCleanupPair<
//   Mappable<PromiseWrapper<User | null>, User>
// > => {
//   const [wrapper, cancel] = fetchDisposable<User | null>('/user');
//   return [{ value: wrapper, map: mapNullablePromiseWrapper }, cancel];
// });
export const user = (): ItemCleanupPair<
  Mappable<PromiseWrapper<User | null>, User>
> => {
  const [wrapper, cancel] = fetchDisposable<User | null>('/user');
  return [{ value: wrapper, map: mapNullablePromiseWrapper }, cancel];
};

// The scalar that two selection sets select on one record: the user's braces and Header's braces both select it in the
// user's run, where it is constructed once. The braces under `friends` select it in each friend's run.
// export const name = iso(`
//   field User.name
// `)(({
//   self,
// }: {
//   readonly self: User;
// }): ItemCleanupPair<Mappable<string, string>> => [
//   { value: self.name, map: applyDirectly },
//   () => {},
// ]);
export const name = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<Mappable<string, string>> => [
  { value: self.name, map: applyDirectly },
  () => {},
];

// Exists only so that the braces under Header's bestFriend differ from the braces under Body's bestFriend.
// export const position = iso(`
//   field User.position
// `)(({
//   self,
// }: {
//   readonly self: User;
// }): ItemCleanupPair<Mappable<string, string>> => [
//   { value: self.position, map: applyDirectly },
//   () => {},
// ]);
export const position = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<Mappable<string, string>> => [
  { value: self.position, map: applyDirectly },
  () => {},
];

// Exists only so that the braces under Body's bestFriend differ from the braces under Header's bestFriend.
// export const email = iso(`
//   field User.email
// `)(({
//   self,
// }: {
//   readonly self: User;
// }): ItemCleanupPair<Mappable<string, string>> => [
//   { value: self.email, map: applyDirectly },
//   () => {},
// ]);
export const email = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<Mappable<string, string>> => [
  { value: self.email, map: applyDirectly },
  () => {},
];

// The scalar in bestFriend's own braces: a pointer's `data`, which the run constructs before the pointer.
// export const bestFriendId = iso(`
//   field User.bestFriendId
// `)(({
//   self,
// }: {
//   readonly self: User;
// }): ItemCleanupPair<Mappable<string | null, string | null>> => [
//   { value: self.bestFriendId, map: applyDirectly },
//   () => {},
// ]);
export const bestFriendId = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<Mappable<string | null, string | null>> => [
  { value: self.bestFriendId, map: applyDirectly },
  () => {},
];

// A pointer with braces of its own ({ bestFriendId }), selected by Header and by Body with different braces under it.
// It is constructed once, so the best friend is fetched once; `map` applies Header's braces and Body's braces to that
// one wrapper. The id can be null, and the fetch can answer null; in both cases the value resolves to null.
// export const bestFriend = iso(`
//   field User.bestFriend to User {
//     bestFriendId
//   }
// `)(({
//   data,
// }: {
//   readonly data: { readonly bestFriendId: string | null };
// }): ItemCleanupPair<Mappable<PromiseWrapper<User | null>, User>> => {
//   if (data.bestFriendId == null) {
//     return [
//       {
//         value: wrapResolvedValue<User | null>(null),
//         map: mapNullablePromiseWrapper,
//       },
//       () => {},
//     ];
//   }
//   const [wrapper, cancel] = fetchDisposable<User | null>(
//     `/users/${data.bestFriendId}`,
//   );
//   return [{ value: wrapper, map: mapNullablePromiseWrapper }, cancel];
// });
export const bestFriend = ({
  data,
}: {
  readonly data: { readonly bestFriendId: string | null };
}): ItemCleanupPair<Mappable<PromiseWrapper<User | null>, User>> => {
  if (data.bestFriendId == null) {
    return [
      {
        value: wrapResolvedValue<User | null>(null),
        map: mapNullablePromiseWrapper,
      },
      () => {},
    ];
  }
  const [wrapper, cancel] = fetchDisposable<User | null>(
    `/users/${data.bestFriendId}`,
  );
  return [{ value: wrapper, map: mapNullablePromiseWrapper }, cancel];
};

// A list pointer: one fetch per friend id, all started in parallel. The runtime constructs the field once and does not
// know that its value is a list; `map` applies the braces under `friends` to each element. The cleanup cancels every
// request.
// export const friends = iso(`
//   field User.friends to Array<User>
// `)(({
//   self,
// }: {
//   readonly self: User;
// }): ItemCleanupPair<
//   Mappable<ReadonlyArray<PromiseWrapper<User | null>>, User>
// > => {
//   const [wrappers, cancel] = joinCleanups(
//     ...self.friendIds.map((id) => fetchDisposable<User | null>(`/users/${id}`)),
//   );
//   return [{ value: wrappers, map: mapNullablePromiseWrappers }, cancel];
// });
export const friends = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<
  Mappable<ReadonlyArray<PromiseWrapper<User | null>>, User>
> => {
  const [wrappers, cancel] = joinCleanups(
    ...self.friendIds.map((id) => fetchDisposable<User | null>(`/users/${id}`)),
  );
  return [{ value: wrappers, map: mapNullablePromiseWrappers }, cancel];
};

// One of the two use sites of bestFriend. It also selects `name`, which the user's braces select too, so the user's run
// selects `name` twice. `data.bestFriend` is what bestFriend's map returned for `{ position }`. The best friend's
// position is read inside its own boundary.
// export const Header = iso(`
//   field User.Header {
//     name
//     bestFriend {
//       position
//     }
//   }
// `)(({
//   data,
// }: {
//   readonly data: {
//     readonly name: string;
//     readonly bestFriend: PromiseWrapper<{ readonly position: string } | null>;
//   };
// }): ItemCleanupPair<Mappable<Component<{}>, Component<{}>>> => {
//   log('creating Header');
//   const BestFriend = () => {
//     const bestFriend = readPromise(data.bestFriend);
//     return bestFriend == null ? 'No best friend' : bestFriend.position;
//   };
//   return [
//     {
//       value: () => (
//         <p>
//           Header: {data.name}, best friend's position:{' '}
//           <Suspense fallback="Loading best friend...">
//             <BestFriend />
//           </Suspense>
//         </p>
//       ),
//       map: applyDirectly,
//     },
//     () => log('destroying Header'),
//   ];
// });
export const Header = ({
  data,
}: {
  readonly data: {
    readonly name: string;
    readonly bestFriend: PromiseWrapper<{ readonly position: string } | null>;
  };
}): ItemCleanupPair<Mappable<Component<{}>, Component<{}>>> => {
  log('creating Header');
  const BestFriend = () => {
    const bestFriend = readPromise(data.bestFriend);
    return bestFriend == null ? 'No best friend' : bestFriend.position;
  };
  return [
    {
      value: () => (
        <p>
          Header: {data.name}, best friend's position:{' '}
          <Suspense fallback="Loading best friend...">
            <BestFriend />
          </Suspense>
        </p>
      ),
      map: applyDirectly,
    },
    () => log('destroying Header'),
  ];
};

// The other use site of bestFriend, with different braces under it ({ email } instead of { position }).
// `data.bestFriend` is what bestFriend's map returned for `{ email }`, from the same wrapper as Header's. The best
// friend's email is read inside its own boundary.
// export const Body = iso(`
//   field User.Body {
//     bestFriend {
//       email
//     }
//   }
// `)(({
//   data,
// }: {
//   readonly data: {
//     readonly bestFriend: PromiseWrapper<{ readonly email: string } | null>;
//   };
// }): ItemCleanupPair<Mappable<Component<{}>, Component<{}>>> => {
//   log('creating Body');
//   const BestFriend = () => {
//     const bestFriend = readPromise(data.bestFriend);
//     return bestFriend == null ? 'No best friend' : bestFriend.email;
//   };
//   return [
//     {
//       value: () => (
//         <p>
//           Body: best friend's email:{' '}
//           <Suspense fallback="Loading best friend...">
//             <BestFriend />
//           </Suspense>
//         </p>
//       ),
//       map: applyDirectly,
//     },
//     () => log('destroying Body'),
//   ];
// });
export const Body = ({
  data,
}: {
  readonly data: {
    readonly bestFriend: PromiseWrapper<{ readonly email: string } | null>;
  };
}): ItemCleanupPair<Mappable<Component<{}>, Component<{}>>> => {
  log('creating Body');
  const BestFriend = () => {
    const bestFriend = readPromise(data.bestFriend);
    return bestFriend == null ? 'No best friend' : bestFriend.email;
  };
  return [
    {
      value: () => (
        <p>
          Body: best friend's email:{' '}
          <Suspense fallback="Loading best friend...">
            <BestFriend />
          </Suspense>
        </p>
      ),
      map: applyDirectly,
    },
    () => log('destroying Body'),
  ];
};

// The entrypoint. Its selection covers these cases:
// - A scalar selected twice on one record: `name` under `user` and `name` in Header's braces, both in the user's run.
//   The run constructs it once.
// - One pointer at two use sites with different braces under it: `bestFriend { position }` in Header and
//   `bestFriend { email }` in Body. bestFriend is constructed once, and its map runs once per use site.
// - A pointer with braces of its own: bestFriend's `{ bestFriendId }`, which the user's run constructs before
//   bestFriend.
// - A list pointer: `friends { name }`, with one run of `{ name }` per friend.
// - A nullable pointer: `user`, whose value resolves to null when `/user` answers null.
//
// `data.user` is what `user`'s map returned for HomePage's braces under `user`: readPromise(data.user) suspends, inside
// the "Loading user..." boundary, until the user's record arrives, and is null when there is no user. Then the page
// shows the user's name, Header, Body, and the friends, each friend inside its own "Loading friend..." boundary. The
// reading components are created once per HomePage, in the field's constructor, not on each render. HomePage's value
// is its component, and `applyDirectly` makes `HomePage {}` give `{}`.
// export const HomePage = iso(`
//   field Query.HomePage {
//     user {
//       name
//       Header
//       Body
//       friends {
//         name
//       }
//     }
//   }
// `)(({
//   data,
// }: {
//   readonly data: {
//     readonly user: PromiseWrapper<{
//       readonly name: string;
//       readonly Header: Component<{}>;
//       readonly Body: Component<{}>;
//       readonly friends: ReadonlyArray<
//         PromiseWrapper<{ readonly name: string } | null>
//       >;
//     } | null>;
//   };
// }): ItemCleanupPair<Mappable<Component<{}>, Component<{}>>> => {
//   log('creating HomePage');
//   const Friend = ({
//     friend,
//   }: {
//     readonly friend: PromiseWrapper<{ readonly name: string } | null>;
//   }) => readPromise(friend)?.name ?? 'No friend';
//   const UserSection = () => {
//     const user = readPromise(data.user);
//     if (user == null) {
//       return <p>No user</p>;
//     }
//     return (
//       <>
//         <p>User: {user.name}</p>
//         <user.Header />
//         <user.Body />
//         <ul>
//           {user.friends.map((friend, index) => (
//             <li key={index}>
//               <Suspense fallback="Loading friend...">
//                 <Friend friend={friend} />
//               </Suspense>
//             </li>
//           ))}
//         </ul>
//       </>
//     );
//   };
//   return [
//     {
//       value: () => (
//         <main>
//           <Suspense fallback={<p>Loading user...</p>}>
//             <UserSection />
//           </Suspense>
//         </main>
//       ),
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
      readonly name: string;
      readonly Header: Component<{}>;
      readonly Body: Component<{}>;
      readonly friends: ReadonlyArray<
        PromiseWrapper<{ readonly name: string } | null>
      >;
    } | null>;
  };
}): ItemCleanupPair<Mappable<Component<{}>, Component<{}>>> => {
  log('creating HomePage');
  const Friend = ({
    friend,
  }: {
    readonly friend: PromiseWrapper<{ readonly name: string } | null>;
  }) => readPromise(friend)?.name ?? 'No friend';
  const UserSection = () => {
    const user = readPromise(data.user);
    if (user == null) {
      return <p>No user</p>;
    }
    return (
      <>
        <p>User: {user.name}</p>
        <user.Header />
        <user.Body />
        <ul>
          {user.friends.map((friend, index) => (
            <li key={index}>
              <Suspense fallback="Loading friend...">
                <Friend friend={friend} />
              </Suspense>
            </li>
          ))}
        </ul>
      </>
    );
  };
  return [
    {
      value: () => (
        <main>
          <Suspense fallback={<p>Loading user...</p>}>
            <UserSection />
          </Suspense>
        </main>
      ),
      map: applyDirectly,
    },
    () => log('destroying HomePage'),
  ];
};
