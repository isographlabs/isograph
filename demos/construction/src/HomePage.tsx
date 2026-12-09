// Query.HomePage and every entity and field its selection reaches: the iso literals the user writes, converted by hand.
// Each literal sits in a comment directly above the code it turns into; there is no compiler and no Babel plugin, and
// there is no schema: every entity and every field, scalars included, is declared here. The runtime knows nothing about
// time or about what fields return. A field on User receives the user's JSON as `self`; a field that points to a User
// record decides when that record exists, and only then loads the selection set written under it, through
// `getSelectionSet`. The PromiseWrapper helpers are a library, not the runtime. The literals' `console.log` calls
// become `log`, which also writes to the log shown under the app.
import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import {
  type PromiseWrapper,
  readPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import { Suspense } from 'react';
import type { Component } from './component';
import { log } from './log';
import { chainDisposable, fetchDisposable } from './promiseHelpers';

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

// Sketch of the target contract, which the runtime does not implement yet: the commented literals below use it, the code
// under each is the current one. A field returns `[{ value, map }, cleanup]`. Construction runs once per record,
// arguments and `data`, and owns the cleanup. For each use site that writes braces after the field, the runtime calls
// `map(value, getSelectionSet)` and the reader gets the result; a use site without braces gets `value`. `map` returns no
// cleanup. `map` must not mutate `value`, which every use site shares. The maps are a library, not the runtime: each
// belongs to the type of the value, not to a field.
//
// type Mappable<V> = { readonly value: V; readonly map: <T>(value: V, getSelectionSet: (record: never) => T) => unknown };
// const applyDirectly = (value, getSelectionSet) => getSelectionSet(value);
// const mapNullablePromiseWrapper = (w, getSelectionSet) => mapPromiseWrapper(w, (r) => (r == null ? null : getSelectionSet(r)));
// const mapNullablePromiseWrappers = (ws, getSelectionSet) => ws.map((w) => mapNullablePromiseWrapper(w, getSelectionSet));

// The pointer from the Query record to the signed-in user. It tests a nullable pointer: `/user` can answer null, and the
// value resolves to null, and `map` never runs a selection set on it.

// export const user = iso(`
//   field Query.user to User
// `)(() => {
//   const [wrapper, cancel] = fetchDisposable('/user');
//   return [{ value: wrapper, map: mapNullablePromiseWrapper }, cancel];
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

// The scalar that two selection sets select on one record: the user's braces and Header's braces both select it in the
// user's run, where it is constructed once. The braces under `friends` select it in each friend's run.

// export const name = iso(`
//   field User.name
// `)(({ self }) => [{ value: self.name, map: applyDirectly }, () => {}]);
export const name = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<string> => [self.name, () => {}];

// Exists only so that the braces under Header's bestFriend differ from the braces under Body's bestFriend.

// export const position = iso(`
//   field User.position
// `)(({ self }) => [{ value: self.position, map: applyDirectly }, () => {}]);
export const position = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<string> => [self.position, () => {}];

// Exists only so that the braces under Body's bestFriend differ from the braces under Header's bestFriend.

// export const email = iso(`
//   field User.email
// `)(({ self }) => [{ value: self.email, map: applyDirectly }, () => {}]);
export const email = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<string> => [self.email, () => {}];

// The scalar in bestFriend's own braces: a pointer's `data`, which the run constructs before the pointer.

// export const bestFriendId = iso(`
//   field User.bestFriendId
// `)(({ self }) => [{ value: self.bestFriendId, map: applyDirectly }, () => {}]);
export const bestFriendId = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<string | null> => [self.bestFriendId, () => {}];

// A pointer with braces of its own ({ bestFriendId }), selected by Header and by Body with different braces under it.
// The id can be null, and the fetch can answer null; in both cases the value is null.

// export const bestFriend = iso(`
//   field User.bestFriend to User {
//     bestFriendId
//   }
// `)(({ data }) => {
//   if (data.bestFriendId === null) return [{ value: wrapResolvedValue(null), map: mapNullablePromiseWrapper }, () => {}];
//   const [wrapper, cancel] = fetchDisposable(`/users/${data.bestFriendId}`);
//   return [{ value: wrapper, map: mapNullablePromiseWrapper }, cancel];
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

// A list pointer: one fetch per friend id, all started in parallel, and one run of the braces under `friends` per friend
// record. loadEntrypoint constructs the field once and does not know that its value is a list; `map` applies the braces
// to each element. The cleanup cancels every request.

// export const friends = iso(`
//   field User.friends to Array<User>
// `)(({ self }) => {
//   const [wrappers, cancel] = joinCleanups(...self.friendIds.map((id) => fetchDisposable(`/users/${id}`)));
//   return [{ value: wrappers, map: mapNullablePromiseWrappers }, cancel];
// });
export const friends = <T extends object>({
  self,
  getSelectionSet,
}: {
  readonly self: User;
  readonly getSelectionSet: (record: User) => ItemCleanupPair<T>;
}): ItemCleanupPair<ReadonlyArray<PromiseWrapper<T | null>>> =>
  joinCleanups(
    ...self.friendIds.map((id): ItemCleanupPair<PromiseWrapper<T | null>> => {
      const [response, cancel] = fetchDisposable<User | null>(`/users/${id}`);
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
    }),
  );

// One of the two use sites of bestFriend. It also selects `name`, which the user's braces select too, so the user's run
// selects `name` twice. The best friend's position is read inside its own boundary.

// export const Header = iso(`
//   field User.Header {
//     name
//     bestFriend {
//       position
//     }
//   }
// `)(({ data }): ItemCleanupPair<Mappable<Component<{}>>> => {
//   console.log('creating Header');
//   const BestFriend = () => {
//     const bestFriend = readPromise(data.bestFriend);
//     return bestFriend === null ? 'No best friend' : bestFriend.position;
//   };
//   return [
//     {
//       value: () => (
//         <p>
//           Header: {data.name}, best friend's position:{' '}
//           <Suspense fallback="Loading best friend..."><BestFriend /></Suspense>
//         </p>
//       ),
//       map: applyDirectly,
//     },
//     () => console.log('destroying Header'),
//   ];
// });
export const Header = ({
  data,
}: {
  readonly data: {
    readonly name: string;
    readonly bestFriend: PromiseWrapper<{ readonly position: string } | null>;
  };
}): ItemCleanupPair<Component<{}>> => {
  log('creating Header');
  const BestFriend = () => {
    const bestFriend = readPromise(data.bestFriend);
    return bestFriend == null ? 'No best friend' : bestFriend.position;
  };
  return [
    () => (
      <p>
        Header: {data.name}, best friend's position:{' '}
        <Suspense fallback="Loading best friend...">
          <BestFriend />
        </Suspense>
      </p>
    ),
    () => log('destroying Header'),
  ];
};

// The other use site of bestFriend, with different braces under it ({ email } instead of { position }). The best
// friend's email is read inside its own boundary.

// export const Body = iso(`
//   field User.Body {
//     bestFriend {
//       email
//     }
//   }
// `)(({ data }): ItemCleanupPair<Mappable<Component<{}>>> => {
//   console.log('creating Body');
//   const BestFriend = () => {
//     const bestFriend = readPromise(data.bestFriend);
//     return bestFriend === null ? 'No best friend' : bestFriend.email;
//   };
//   return [
//     {
//       value: () => (
//         <p>
//           Body: best friend's email:{' '}
//           <Suspense fallback="Loading best friend..."><BestFriend /></Suspense>
//         </p>
//       ),
//       map: applyDirectly,
//     },
//     () => console.log('destroying Body'),
//   ];
// });
export const Body = ({
  data,
}: {
  readonly data: {
    readonly bestFriend: PromiseWrapper<{ readonly email: string } | null>;
  };
}): ItemCleanupPair<Component<{}>> => {
  log('creating Body');
  const BestFriend = () => {
    const bestFriend = readPromise(data.bestFriend);
    return bestFriend == null ? 'No best friend' : bestFriend.email;
  };
  return [
    () => (
      <p>
        Body: best friend's email:{' '}
        <Suspense fallback="Loading best friend...">
          <BestFriend />
        </Suspense>
      </p>
    ),
    () => log('destroying Body'),
  ];
};

// The entrypoint. Its selection covers these cases:
// - A scalar selected twice on one record: `name` under `user` and `name` in Header's braces, both in the user's run.
//   The run constructs it once.
// - One pointer at two use sites with different braces under it: `bestFriend { position }` in Header and
//   `bestFriend { email }` in Body.
// - A pointer with braces of its own: bestFriend's `{ bestFriendId }`, which the user's run constructs before
//   bestFriend.
// - A list pointer: `friends { name }`, with one run of `{ name }` per friend.
// - A nullable pointer: `user`, whose value is null when `/user` answers null.
//
// data.user holds the selection set on the user's record: readPromise(data.user) suspends, inside the "Loading user..."
// boundary, until the user's record arrives, and is null when there is no user. Then the page shows the user's name,
// Header, Body, and the friends, each friend inside its own "Loading friend..." boundary. The reading components are
// created once per HomePage, in the field's constructor, not on each render.
//
// In the commented literal, HomePage's value is its component, and `applyDirectly` makes `HomePage {}` give `{}`.
// `data.user` is what `user`'s map (`mapNullablePromiseWrapper`) returned for HomePage's braces under `user`.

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
// `)(({ data }): ItemCleanupPair<Mappable<Component<{}>>> => {
//   console.log('creating HomePage');
//   const Friend = ({ friend }) => readPromise(friend)?.name ?? 'No friend';
//   const UserSection = () => {
//     const user = readPromise(data.user);
//     if (user === null) return <p>No user</p>;
//     return (
//       <>
//         <p>User: {user.name}</p>
//         <user.Header />
//         <user.Body />
//         <ul>
//           {user.friends.map((friend, index) => (
//             <li key={index}>
//               <Suspense fallback="Loading friend..."><Friend friend={friend} /></Suspense>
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
//           <Suspense fallback={<p>Loading user...</p>}><UserSection /></Suspense>
//         </main>
//       ),
//       map: applyDirectly,
//     },
//     () => console.log('destroying HomePage'),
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
}): ItemCleanupPair<Component<{}>> => {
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
    () => (
      <main>
        <Suspense fallback={<p>Loading user...</p>}>
          <UserSection />
        </Suspense>
      </main>
    ),
    () => log('destroying HomePage'),
  ];
};
