// The fields of the data layer. The application selects them by name. It
// does not import this file, and it does not know which of these fields
// send a request.
//
// A field's function receives `self`, the backing value of the record that
// the field is constructed on, and `data`, the object for the field's own
// selection set. `promisedRecord.ts` states what a field declared with `to`
// returns. A field declared `@disposable` returns a pair of that and a
// cleanup, which the runtime calls when the entrypoint is destroyed.
import { joinCleanups } from '@isograph/disposable-types';
import { applyDirectly } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import { log } from '../log';
import type { President } from './entities';
import { fetchDisposable } from './fakeEndpoint';
import { promisedRecord, promisedRecords } from './promisedRecord';

// The fields that read a value off their record. The record that such a
// field leads to exists already, so `applyDirectly(value, record)` gives a
// reader without a selection set the value, and a reader with one its object
// for the record.

export const number = iso(`
  field President.number to Int
`)(({ self }) => {
  log('constructing', 'President.number');
  return applyDirectly(self.number, self.number);
});

export const name = iso(`
  field President.name to Name
`)(({ self }) => {
  log('constructing', 'President.name');
  return applyDirectly(self.name, self.name);
});

export const yearsInOffice = iso(`
  field President.yearsInOffice to String
`)(({ self }) => {
  log('constructing', 'President.yearsInOffice');
  return applyDirectly(self.yearsInOffice, self.yearsInOffice);
});

export const portraitUrl = iso(`
  field President.portraitUrl to String
`)(({ self }) => {
  log('constructing', 'President.portraitUrl');
  return applyDirectly(self.portraitUrl, self.portraitUrl);
});

export const portraitCredit = iso(`
  field President.portraitCredit to String
`)(({ self }) => {
  log('constructing', 'President.portraitCredit');
  return applyDirectly(self.portraitCredit, self.portraitCredit);
});

export const asString = iso(`
  field Name.asString to String
`)(({ self }) => {
  log('constructing', 'Name.asString');
  return applyDirectly(self, self);
});

export const uppercase = iso(`
  field String.uppercase to String
`)(({ self }) => {
  log('constructing', 'String.uppercase');
  const uppercased = self.toUpperCase();
  return applyDirectly(uppercased, uppercased);
});

// The fields that send a request for the record they lead to. The fields
// selected under one of them are constructed when its request is answered,
// and nothing is constructed when the answer is null.
//
// The runtime constructs a field once on a record, however many selection
// sets select it. So one constructed entrypoint requests no URL twice.

export const president = iso(`
  field Presidency.president to President @disposable
`)(({ self }) => {
  const [wrapper, cancel] = fetchDisposable<typeof President | null>(
    `/presidents/${self}`,
  );
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', 'Presidency.president');
      cancel();
    },
  ];
});

// The president before. The field requests the relationship, and the
// endpoint answers with the other president's record, or with null. Its own
// selection set, `{ number }`, arrives as `data`.
export const predecessor = iso(`
  field President.predecessor to President @disposable {
    number
  }
`)(({ data }) => {
  const [wrapper, cancel] = fetchDisposable<typeof President | null>(
    `/presidents/${data.number}/predecessor`,
  );
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', 'President.predecessor');
      cancel();
    },
  ];
});

export const successor = iso(`
  field President.successor to President @disposable {
    number
  }
`)(({ data }) => {
  const [wrapper, cancel] = fetchDisposable<typeof President | null>(
    `/presidents/${data.number}/successor`,
  );
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', 'President.successor');
      cancel();
    },
  ];
});

// Mount Rushmore has four faces, numbered from the left.
const mountRushmoreFaces: ReadonlyArray<number> = [1, 2, 3, 4];

// A field that leads to several records. Each face is a request of its own,
// and all four start when the field is constructed.
export const mountRushmore = iso(`
  field Query.mountRushmore to President @disposable
`)(() => {
  const [wrappers, cancel] = joinCleanups(
    ...mountRushmoreFaces.map((face) =>
      fetchDisposable<typeof President | null>(`/mount-rushmore/${face}`),
    ),
  );
  return [
    promisedRecords(wrappers),
    function cleanup() {
      log('destroying', 'Query.mountRushmore');
      cancel();
    },
  ];
});
