// Query.HomePage and every entity and field its selection reaches. Each field is written as its author writes it, in
// an `iso` call that gives the field's function its types. `__isograph/iso.ts` stands in for the generated file. There
// is no compiler, no Babel plugin and no schema: every entity and every field, scalars included, is declared here.
//
// A field receives `{ data, parameters, self }`: its braces' value, its arguments, and its record's backing data. A
// field declared without `to` returns its value, and no reader writes braces under it. A field declared with `to`
// returns `{ noSelectionSet, mergedSelectionSet, readerSelectionSet }`. `noSelectionSet` returns what a reader that
// wrote no braces under the field gets. `mergedSelectionSet` is called once when some reader wrote braces under the
// field. It receives `constructRecord`, which constructs the fields selected on one record and returns them with their
// cleanup. The field calls it once on each record it leads to and returns the results in its own structure, with one
// cleanup for them. `readerSelectionSet` is called once for each reader that wrote braces, with what
// `mergedSelectionSet` returned and that reader's `read` function. It returns that structure with each record's
// constructed fields replaced by the reader's object. A field declared `@disposable` returns a pair of what it would
// otherwise return and a cleanup. A field without the directive has no cleanup.
import {
  applyDirectly,
  type NotSet,
  type PromiseWrapper,
  readPromise,
  transpose,
} from '@isograph/runtime';
import { type ItemCleanupPair, joinCleanups } from '@isograph/disposable-types';
import { Suspense } from 'react';
import { iso } from './__isograph/iso';
import { log } from './log';
import { fetchDisposable, mapPromiseWrapper } from './promiseHelpers';

const noop = (): void => {};

/**
 * The `mergedSelectionSet` function of a field that leads to one record through a wrapper, where the record can be
 * null. The fields on the record are constructed when the wrapper resolves. The cleanup disposes them, and disposes
 * them on arrival when the record arrives after the cleanup ran.
 */
const mergedSelectionSetOfNullablePromiseWrapper =
  <R,>(wrapper: PromiseWrapper<R | null>) =>
  <C,>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ): ItemCleanupPair<PromiseWrapper<C | null>> =>
    // `as`: NOT_SET is private to the runtime, so `constructRecord` cannot return it.
    transpose<C | null>(
      mapPromiseWrapper(
        wrapper,
        (record): ItemCleanupPair<Exclude<C, NotSet> | null> =>
          record == null
            ? [null, noop]
            : (constructRecord(record) as ItemCleanupPair<Exclude<C, NotSet>>),
      ),
    );

/**
 * The `readerSelectionSet` function of such a field. A reader gets a wrapper of its object, or of null when the record
 * is null.
 */
const readerSelectionSetOfNullablePromiseWrapper = <C, T extends object>(
  constructed: PromiseWrapper<C | null>,
  read: (constructedRecord: C) => T,
): PromiseWrapper<T | null> =>
  mapPromiseWrapper(constructed, (constructedRecord) =>
    constructedRecord == null ? null : read(constructedRecord),
  );

/**
 * The `mergedSelectionSet` function of a field that leads to a list of records, each through a wrapper of its own,
 * where a record can be null.
 */
const mergedSelectionSetOfListOfNullablePromiseWrappers =
  <R,>(list: ReadonlyArray<PromiseWrapper<R | null>>) =>
  <C,>(
    constructRecord: (record: R) => ItemCleanupPair<C>,
  ): ItemCleanupPair<ReadonlyArray<PromiseWrapper<C | null>>> =>
    joinCleanups(
      ...list.map((wrapper) =>
        mergedSelectionSetOfNullablePromiseWrapper(wrapper)(constructRecord),
      ),
    );

/**
 * The `readerSelectionSet` function of such a field. A reader gets a list with one wrapper per record, of its object or
 * of null.
 */
const readerSelectionSetOfListOfNullablePromiseWrappers = <C, T extends object>(
  constructed: ReadonlyArray<PromiseWrapper<C | null>>,
  read: (constructedRecord: C) => T,
): ReadonlyArray<PromiseWrapper<T | null>> =>
  constructed.map((wrapper) =>
    readerSelectionSetOfNullablePromiseWrapper(wrapper, read),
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
// in HomePage. It is constructed once, so /user is fetched once. Its `mergedSelectionSet` is called once, and
// constructs the fields under `user` on the user's record when /user answers. Its `readerSelectionSet` is called twice,
// once per reader, and each reader's object is built from those constructed fields. `/user` can answer null. A reader
// with a selection set then gets a wrapper that resolves to null, and nothing is constructed under `user`. A reader
// without braces does not get the user's JSON. It gets a wrapper of whether there is a user.
export const user = iso(`
  field Query.user to User @disposable
`)(() => {
  const [wrapper, cancel] = fetchDisposable<typeof User | null>('/user');
  return [
    {
      noSelectionSet: () =>
        mapPromiseWrapper(wrapper, (record) => record != null),
      mergedSelectionSet: mergedSelectionSetOfNullablePromiseWrapper(wrapper),
      readerSelectionSet: readerSelectionSetOfNullablePromiseWrapper,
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
  return applyDirectly(self.name, self.name);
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
// it has the same `mergedSelectionSet` and `readerSelectionSet`, and a reader without braces gets a wrapper of whether
// there is a best friend.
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
      mergedSelectionSet: mergedSelectionSetOfNullablePromiseWrapper(wrapper),
      readerSelectionSet: readerSelectionSetOfNullablePromiseWrapper,
    },
    function cleanup() {
      log('destroying bestFriend');
      cancel();
    },
  ];
});

// A pointer from a user's record to a list of users' records, selected under HomePage's `user`. The ids are on the
// user's record, so the list exists as soon as the field does. Each friend is its own request, and all of them start
// when the field is constructed. `mergedSelectionSet` returns one wrapper per friend and calls `constructRecord` on
// each friend's record when it arrives, so the fields under `friends` are constructed once on each friend's record. The
// runtime does not know that the field leads to a list. A reader without braces gets one wrapper per friend of whether
// there is such a user.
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
      mergedSelectionSet:
        mergedSelectionSetOfListOfNullablePromiseWrappers(wrappers),
      readerSelectionSet: readerSelectionSetOfListOfNullablePromiseWrappers,
    },
    function cleanup() {
      log('destroying friends');
      cancel();
    },
  ];
});

// A client field on Query that HomePage selects. It is the first use site of `user`: `data.user` is the result of
// user's `readerSelectionSet` for the reader `{ email name { asString { uppercase } } }`. It is read inside its own
// boundary. It is declared `@disposable` to show a field without `to` that returns a pair. Its cleanup releases nothing
// and only writes to the log. HomePage is the same kind of field without the directive.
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
// `data.Header` is Header's component. `data.user` is the result of user's `readerSelectionSet` for HomePage's braces:
// the name is read inside its own boundary, which suspends until /user answers. The friends' names are read inside one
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
