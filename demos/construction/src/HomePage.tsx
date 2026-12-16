// Query.HomePage and every entity and field its selection reaches. Each field
// is written as its author writes it, in a call of the iso function. The
// compiler generates `__isograph/` from these literals, and the overload of
// the iso function it generates for a literal gives the field's function its
// types. The Babel plugin replaces each call with the function it is given.
// There is no schema: every entity, scalars included, is declared here, and so
// is every field except the pages of the other three tabs and
// `PredecessorChain`.
//
// A field receives `{ data, parameters, self }`: its braces' value, its
// arguments, and its record's backing data. A field declared without `to`
// returns its value, and no reader writes braces under it. A field declared
// with `to` returns
// `{ noSelectionSet, mergedSelectionSet, readerSelectionSet }`.
// `noSelectionSet` returns what a reader that wrote no braces under the field
// gets. `mergedSelectionSet` is called once when some reader wrote braces under
// the field. It receives `constructRecord`, which constructs the fields
// selected on one record and returns them with their cleanup. The field calls
// it once on each record it leads to and returns the results in its own
// structure, with one cleanup for them. `readerSelectionSet` is called once for
// each reader that wrote braces, with what `mergedSelectionSet` returned and
// that reader's `read` function. It returns that structure with each record's
// constructed fields replaced by the reader's object. A field declared
// `@disposable` returns a pair of what it would otherwise return and a cleanup.
// A field without the directive has no cleanup.
import { applyDirectly, readPromise } from '@isograph/runtime';
import { joinCleanups } from '@isograph/disposable-types';
import { Suspense } from 'react';
import { iso } from './__isograph/iso';
import { log } from './log';
import {
  fetchDisposable,
  mapPromiseWrapper,
  mergedSelectionSetOfListOfNullablePromiseWrappers,
  mergedSelectionSetOfNullablePromiseWrapper,
  readerSelectionSetOfListOfNullablePromiseWrappers,
  readerSelectionSetOfNullablePromiseWrapper,
} from './promiseHelpers';

export const Query = iso(`entity Query`)<null>();

// A president of the United States. `number` counts the presidencies in
// order, so George Washington's is 1. `othersOnMountRushmore` holds the
// numbers of the other presidents carved on Mount Rushmore, and is empty for a
// president who is not carved there.
export const President = iso(`entity President`)<{
  readonly number: number;
  readonly name: string;
  readonly yearsInOffice: string;
  readonly othersOnMountRushmore: ReadonlyArray<number>;
}>();

export const StringEntity = iso(`entity String`)<string>();

export const Int = iso(`entity Int`)<number>();

// A name is backed by a string. It is its own entity, so a field on String,
// such as `uppercase`, is not a field on a name.
export const Name = iso(`entity Name`)<string>();

// The pointer from the Query record to the president that every tab starts
// from, Thomas Jefferson. Every entrypoint selects it at two use sites with
// different braces under it. In HomePage's entrypoint the braces are
// `{ name { asString { uppercase } } yearsInOffice }` in Header and
// `{ name predecessor { name } othersOnMountRushmore { name } }` in HomePage.
// An entrypoint constructs it once, so /featured-president is fetched once
// each time a tab is selected. Its `mergedSelectionSet` is called once, and
// constructs the fields under `featuredPresident` on the president's record
// when /featured-president answers. Its `readerSelectionSet` is called twice,
// once per reader, and each reader's object is built from those constructed
// fields. The type of the body of /featured-president admits null. When the
// body is null, a reader with a selection set gets a wrapper that resolves to
// null, and nothing is constructed under `featuredPresident`. A reader without
// braces does not get the president's JSON. It gets a wrapper of whether there
// is a president.
export const featuredPresident = iso(`
  field Query.featuredPresident to President @disposable
`)(() => {
  const [wrapper, cancel] = fetchDisposable<typeof President | null>(
    '/featured-president',
  );
  return [
    {
      noSelectionSet: () =>
        mapPromiseWrapper(wrapper, (record) => record != null),
      mergedSelectionSet: mergedSelectionSetOfNullablePromiseWrapper(wrapper),
      readerSelectionSet: readerSelectionSetOfNullablePromiseWrapper,
    },
    function cleanup() {
      log('destroying', 'featuredPresident');
      cancel();
    },
  ];
});

// A pointer from a president's record to a Name record. HomePage selects it
// without braces and gets the string. Header selects
// `name { asString { uppercase } }` and gets the object for those braces, built
// on the name. On the featured president's record `name` therefore has two
// readers, one of each kind.
export const name = iso(`
  field President.name to Name
`)(({ self }) => {
  log('constructing', 'name');
  return applyDirectly(self.name, self.name);
});

// A pointer from a Name record to the String record that is the same string.
export const asString = iso(`
  field Name.asString to String
`)(({ self }) => {
  log('constructing', 'asString');
  return applyDirectly(self, self);
});

// A field on String. Its record is the string, which arrives as `self`.
export const uppercase = iso(`
  field String.uppercase to String
`)(({ self }) => {
  log('constructing', 'uppercase');
  const uppercased = self.toUpperCase();
  return applyDirectly(uppercased, uppercased);
});

// Selected under Header's `featuredPresident`, so that Header's braces under
// `featuredPresident` differ from HomePage's.
export const yearsInOffice = iso(`
  field President.yearsInOffice to String
`)(({ self }) => {
  log('constructing', 'yearsInOffice');
  return applyDirectly(self.yearsInOffice, self.yearsInOffice);
});

// Selected in predecessor's own braces.
export const number = iso(`
  field President.number to Int
`)(({ self }) => {
  log('constructing', 'number');
  return applyDirectly(self.number, self.number);
});

// A pointer from a president's record to the record of the president before,
// selected under HomePage's `featuredPresident`. Its own braces, `{ number }`,
// are built on the president's record and arrive as `data`. The president
// before number n has the number n - 1. George Washington has the number 1
// and no predecessor: on his record the field requests /presidents/0, which
// answers null, so nothing is constructed below the field, and a reader gets
// null. It leads to its record the way `featuredPresident` does, so it has the
// same `mergedSelectionSet` and `readerSelectionSet`, and a reader without
// braces gets a wrapper of whether there is a predecessor.
export const predecessor = iso(`
  field President.predecessor to President @disposable {
    number
  }
`)(({ data }) => {
  const [wrapper, cancel] = fetchDisposable<typeof President | null>(
    `/presidents/${data.number - 1}`,
  );
  return [
    {
      noSelectionSet: () =>
        mapPromiseWrapper(wrapper, (record) => record != null),
      mergedSelectionSet: mergedSelectionSetOfNullablePromiseWrapper(wrapper),
      readerSelectionSet: readerSelectionSetOfNullablePromiseWrapper,
    },
    function cleanup() {
      log('destroying', 'predecessor');
      cancel();
    },
  ];
});

// A pointer from a president's record to the records of the other presidents
// carved on Mount Rushmore, selected under HomePage's `featuredPresident`. The
// numbers are on the president's record, so the list exists as soon as the
// field does. Each president is its own request, and all of them start when
// the field is constructed. `mergedSelectionSet` returns one wrapper per
// president and calls `constructRecord` on each president's record when it
// arrives, so the fields under `othersOnMountRushmore` are constructed once on
// each of those records. The runtime does not know that the field leads to a
// list. A reader without braces gets one wrapper per president of whether
// there is such a president.
export const othersOnMountRushmore = iso(`
  field President.othersOnMountRushmore to President @disposable
`)(({ self }) => {
  const [wrappers, cancel] = joinCleanups(
    ...self.othersOnMountRushmore.map((number) =>
      fetchDisposable<typeof President | null>(`/presidents/${number}`),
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
      log('destroying', 'othersOnMountRushmore');
      cancel();
    },
  ];
});

// A client field on Query that HomePage selects. It is the first use site of
// `featuredPresident`: `data.featuredPresident` is the result of
// featuredPresident's `readerSelectionSet` for the reader
// `{ name { asString { uppercase } } yearsInOffice }`. It is read inside its
// own boundary. It is declared `@disposable` to show a field without `to` that
// returns a pair. Its cleanup releases nothing and only writes to the log.
// HomePage is the same kind of field without the directive.
export const Header = iso(`
  field Query.Header @disposable {
    featuredPresident {
      name {
        asString {
          uppercase
        }
      }
      yearsInOffice
    }
  }
`)(({ data }) => {
  log('creating', 'Header');
  const NameAndYears = () => {
    const presidentData = readPromise(data.featuredPresident);
    return presidentData == null
      ? 'No president'
      : `${presidentData.name.asString.uppercase} (${presidentData.yearsInOffice})`;
  };
  return [
    function HeaderComponent() {
      return (
        <p className="header">
          <span className="label">Header:</span>{' '}
          <Suspense fallback="Loading president...">
            <NameAndYears />
          </Suspense>
        </p>
      );
    },
    function cleanup() {
      log('destroying', 'Header');
    },
  ];
});

// The entrypoint of the Home tab. Its selection tests:
// - One field constructed once and selected at two use sites with different
//   braces under it: `featuredPresident`, with Header's braces
//   `{ name { asString { uppercase } } yearsInOffice }` and HomePage's
//   `{ name predecessor { name } othersOnMountRushmore { name } }`. Both use
//   sites read the same constructed `featuredPresident`. Its steps run once on
//   the president's record and construct each field selected there once. Each
//   reader's object is built from that run, so neither reader gets the other's
//   field.
// - The same structure one level down: `predecessor { name }` under
//   `featuredPresident`. `predecessor` sits on the president's record, has
//   braces of its own, and has braces under it.
// - A field that leads to a list of records: `othersOnMountRushmore { name }`
//   under `featuredPresident`. `name` is constructed once on each of those
//   presidents' records.
// - A client field on Query selected by another: HomePage selects Header, which
//   is constructed before HomePage's braces.
//
// The tab sends five requests, each to a URL of its own: /featured-president,
// then /presidents/2 for the predecessor and /presidents/1, /presidents/16
// and /presidents/26 for the presidents on Mount Rushmore.
//
// `data.Header` is Header's component. `data.featuredPresident` is the result
// of featuredPresident's `readerSelectionSet` for HomePage's braces: the name
// is read inside its own boundary, which suspends until /featured-president
// answers. The names of the presidents on Mount Rushmore are read inside one
// boundary, which suspends until each of their requests has answered.
// HomePage's value is its component.
export const HomePage = iso(`
  field Query.HomePage {
    Header
    featuredPresident {
      name
      predecessor {
        name
      }
      othersOnMountRushmore {
        name
      }
    }
  }
`)(({ data }) => {
  log('creating', 'HomePage');
  const Name = () =>
    readPromise(data.featuredPresident)?.name ?? 'No president';
  const PredecessorName = () => {
    const presidentData = readPromise(data.featuredPresident);
    if (presidentData == null) {
      return 'No president';
    }
    return readPromise(presidentData.predecessor)?.name ?? 'No predecessor';
  };
  const NamesOfOthersOnMountRushmore = () => {
    const presidentData = readPromise(data.featuredPresident);
    if (presidentData == null) {
      return 'No president';
    }
    return presidentData.othersOnMountRushmore
      .map((other) => readPromise(other)?.name ?? 'No such president')
      .join(', ');
  };
  return function HomePageComponent() {
    return (
      <main>
        <data.Header />
        <p>
          <span className="label">President:</span>{' '}
          <Suspense fallback="Loading president...">
            <Name />
          </Suspense>
        </p>
        <p>
          <span className="label">Predecessor:</span>{' '}
          <Suspense fallback="Loading predecessor...">
            <PredecessorName />
          </Suspense>
        </p>
        <p>
          <span className="label">Also on Mount Rushmore:</span>{' '}
          <Suspense fallback="Loading presidents...">
            <NamesOfOthersOnMountRushmore />
          </Suspense>
        </p>
      </main>
    );
  };
});
