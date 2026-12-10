// Query.HomePage and every entity and field its selection reaches. Each field is written as its author writes it, in
// an `iso` call that gives the field's function its types. `__isograph/iso.ts` stands in for the generated file. There
// is no compiler, no Babel plugin and no schema: every entity and every field, scalars included, is declared here.
//
// A field receives `{ data, parameters, self }`: its braces' value, its arguments, and its record's backing data. A
// field declared without `to` returns its value, and no reader writes braces under it. A field declared with `to`
// returns `{ noSelectionSet, selectionSet }`. `noSelectionSet` returns what a reader that wrote no braces under the
// field gets. `selectionSet` is called once for each reader that wrote braces. It receives that reader's `read`
// function, calls it on each record the field leads to, and returns that reader's result. The runtime constructs the
// fields under this field on a record the first time a reader reads that record, and every reader's object for that
// record is built from that one construction. `selectionSet` hands every reader the same record value, and the field
// does not call `read` after its cleanup ran. A field declared `@disposable` returns a pair of what it would otherwise
// return and a cleanup. A field without the directive has no cleanup.
import {
  applyDirectly,
  type PromiseWrapper,
  readPromise,
} from '@isograph/runtime';
import { joinCleanups } from '@isograph/disposable-types';
import { Suspense } from 'react';
import { iso } from './__isograph/iso';
import { log } from './log';
import { fetchDisposable, mapPromiseWrapper } from './promiseHelpers';

/**
 * The `selectionSet` function of a field that leads to one record through a wrapper, where the record can be null. A
 * reader gets a wrapper of its object, or of null when the record is null.
 */
const mapNullablePromiseWrapper =
  <R,>(wrapper: PromiseWrapper<R | null>) =>
  <T extends object>(read: (record: R) => T): PromiseWrapper<T | null> =>
    mapPromiseWrapper(wrapper, (record) =>
      record == null ? null : read(record),
    );

// An entity's backing data is the `self` its fields receive. The user exports the entity's literal as a const. Fields
// and generated files import that const as a type and write `typeof User` for the backing type. There is no second
// export of a type. The Query record is backed by null, and a User record by the user's JSON. Nothing reads the
// const's value, and its name is the author's choice: `StringEntity` avoids JavaScript's global `String`.
/**
 * The `selectionSet` function of a field that leads to a list of records, each through a wrapper of its own, where a
 * record can be null. A reader gets a list with one wrapper per record, of its object or of null.
 */
const mapListOfNullablePromiseWrappers =
  <R,>(list: ReadonlyArray<PromiseWrapper<R | null>>) =>
  <T extends object>(
    read: (record: R) => T,
  ): ReadonlyArray<PromiseWrapper<T | null>> =>
    list.map((wrapper) =>
      mapPromiseWrapper(wrapper, (record) =>
        record == null ? null : read(record),
      ),
    );

export const Query = iso(`entity Query`)<null>();

export const User = iso(`entity User`)<{
  readonly name: string;
  readonly email: string;
  readonly bestFriendId: string;
  readonly friendIds: ReadonlyArray<string>;
}>();

export const StringEntity = iso(`entity String`)<string>();

// A name is backed by a string. It is its own entity, so a field on String, such as `uppercase`, is not a field on a
// name.
export const Name = iso(`entity Name`)<string>();

// The pointer from the Query record to the signed-in user, selected at two use sites with different braces under it:
// `user { email name { asString { uppercase } } }` in Header and `user { name bestFriend { name } friends { name } }`
// in HomePage. It is constructed once, so /user is fetched once. Its `selectionSet` is called twice, once per reader.
// The fields under `user` are constructed on the user's record once, when the first reader reads it, and each reader's
// object is built from them. `/user` can answer null. A reader with a selection set then gets a wrapper that resolves
// to null, and nothing is constructed under `user`. A reader without braces does not get the user's JSON. It gets a
// wrapper of whether there is a user.
export const user = iso(`
  field Query.user to User @disposable
`)(() => {
  const [wrapper, cancel] = fetchDisposable<typeof User | null>('/user');
  return [
    {
      noSelectionSet: () =>
        mapPromiseWrapper(wrapper, (record) => record != null),
      selectionSet: mapNullablePromiseWrapper(wrapper),
    },
    function cleanup() {
      log('destroying user');
      cancel();
    },
  ];
});

// A pointer from a user's record to a Name record. HomePage selects it without braces and gets the string. Header
// selects `name { asString { uppercase } }` and gets the object for those braces, built on the name. On the user's
// record `name` therefore has two readers, one of each kind.
export const name = iso(`
  field User.name to Name
`)(({ self }) => {
  log('constructing name');
  const value = self.name;
  return {
    noSelectionSet: () => value,
    selectionSet: <T extends object>(read: (record: string) => T) =>
      read(value),
  };
});

// A pointer from a Name record to the String record that is the same string.
export const asString = iso(`
  field Name.asString to String
`)(({ self }) => {
  log('constructing asString');
  return applyDirectly(self, self);
});

// A field on String. Its record is the string, which arrives as `self`.
export const uppercase = iso(`
  field String.uppercase to String
`)(({ self }) => {
  log('constructing uppercase');
  const uppercased = self.toUpperCase();
  return applyDirectly(uppercased, uppercased);
});

// Selected under Header's `user`, so that Header's braces under `user` differ from HomePage's.
export const email = iso(`
  field User.email to String
`)(({ self }) => {
  log('constructing email');
  return applyDirectly(self.email, self.email);
});

// Selected in bestFriend's own braces.
export const bestFriendId = iso(`
  field User.bestFriendId to String
`)(({ self }) => {
  log('constructing bestFriendId');
  return applyDirectly(self.bestFriendId, self.bestFriendId);
});

// A pointer from a user's record to another user's record, selected under HomePage's `user`. Its own braces, `{
// bestFriendId }`, are built on the user's record and arrive as `data`. It leads to its record the way `user` does, so
// it has the same `selectionSet`, and a reader without braces gets a wrapper of whether there is a best friend.
export const bestFriend = iso(`
  field User.bestFriend to User @disposable {
    bestFriendId
  }
`)(({ data }) => {
  const [wrapper, cancel] = fetchDisposable<typeof User | null>(
    `/users/${data.bestFriendId}`,
  );
  return [
    {
      noSelectionSet: () =>
        mapPromiseWrapper(wrapper, (record) => record != null),
      selectionSet: mapNullablePromiseWrapper(wrapper),
    },
    function cleanup() {
      log('destroying bestFriend');
      cancel();
    },
  ];
});

// A pointer from a user's record to a list of users' records, selected under HomePage's `user`. The ids are on the
// user's record, so the list exists as soon as the field does. Each friend is its own request, and all of them start
// when the field is constructed. `selectionSet` returns one wrapper per friend and calls `read` on each friend's record
// when it arrives, so the runtime constructs the fields under `friends` once on each friend's record. The runtime does
// not know that the field leads to a list. A reader without braces gets one wrapper per friend of whether there is such
// a user.
export const friends = iso(`
  field User.friends to User @disposable
`)(({ self }) => {
  const [wrappers, cancel] = joinCleanups(
    ...self.friendIds.map((id) =>
      fetchDisposable<typeof User | null>(`/users/${id}`),
    ),
  );
  return [
    {
      noSelectionSet: () =>
        wrappers.map((wrapper) =>
          mapPromiseWrapper(wrapper, (record) => record != null),
        ),
      selectionSet: mapListOfNullablePromiseWrappers(wrappers),
    },
    function cleanup() {
      log('destroying friends');
      cancel();
    },
  ];
});

// A client field on Query that HomePage selects. It is the first use site of `user`: `data.user` is the result of
// user's `selectionSet` for the reader `{ email name { asString { uppercase } } }`. It is read inside its own boundary.
// It is declared `@disposable` to show a field without `to` that returns a pair. Its cleanup releases nothing and only
// writes to the log. HomePage is the same kind of field without the directive.
export const Header = iso(`
  field Query.Header @disposable {
    user {
      email
      name {
        asString {
          uppercase
        }
      }
    }
  }
`)(({ data }) => {
  log('creating Header');
  const Email = () => {
    const userData = readPromise(data.user);
    return userData == null
      ? 'No user'
      : `${userData.name.asString.uppercase} (${userData.email})`;
  };
  return [
    function HeaderComponent() {
      return (
        <p>
          Header:{' '}
          <Suspense fallback="Loading user...">
            <Email />
          </Suspense>
        </p>
      );
    },
    function cleanup() {
      log('destroying Header');
    },
  ];
});

// The entrypoint. Its selection tests:
// - One field constructed once and selected at two use sites with different braces under it: `user { email name {
//   asString { uppercase } } }` in Header's braces and `user { name bestFriend { name } friends { name } }` in
//   HomePage's. Both use sites read the same constructed `user`. Its steps run once on the user's record and construct
//   each field selected there once. Each reader's object is built from that run, so neither reader gets the other's
//   field.
// - The same structure one level down: `bestFriend { name }` under `user`. `bestFriend` sits on the user's record, has
//   braces of its own, and has braces under it.
// - A field that leads to a list of records: `friends { name }` under `user`. `name` is constructed once on each
//   friend's record.
// - A client field on Query selected by another: HomePage selects Header, which is constructed before HomePage's
//   braces.
//
// `data.Header` is Header's component. `data.user` is the result of user's `selectionSet` for HomePage's braces: the
// name is read inside its own boundary, which suspends until /user answers. The friends' names are read inside one
// boundary, which suspends until every friend's request has answered. HomePage's value is its component.
export const HomePage = iso(`
  field Query.HomePage {
    Header
    user {
      name
      bestFriend {
        name
      }
      friends {
        name
      }
    }
  }
`)(({ data }) => {
  log('creating HomePage');
  const Name = () => readPromise(data.user)?.name ?? 'No user';
  const BestFriendName = () => {
    const userData = readPromise(data.user);
    if (userData == null) {
      return 'No user';
    }
    return readPromise(userData.bestFriend)?.name ?? 'No best friend';
  };
  const FriendNames = () => {
    const userData = readPromise(data.user);
    if (userData == null) {
      return 'No user';
    }
    return userData.friends
      .map((friend) => readPromise(friend)?.name ?? 'No such user')
      .join(', ');
  };
  return function HomePageComponent() {
    return (
      <main>
        <data.Header />
        <p>
          User:{' '}
          <Suspense fallback="Loading user...">
            <Name />
          </Suspense>
        </p>
        <p>
          Best friend:{' '}
          <Suspense fallback="Loading best friend...">
            <BestFriendName />
          </Suspense>
        </p>
        <p>
          Friends:{' '}
          <Suspense fallback="Loading friends...">
            <FriendNames />
          </Suspense>
        </p>
      </main>
    );
  };
});
