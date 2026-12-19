import { applyDirectly } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import { log } from '../log';
import type { President } from './entities';
import { type Cursor, fetchDisposable } from './fakeEndpoint';
import { type Page, paginated, promisedFirstPage } from './paginated';
import { promisedRecord } from './promisedRecord';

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

export const president = iso(`
  field Root.president(number: Int) to President @disposable
`)(({ parameters: [number] }) => {
  const [wrapper, cancel] = fetchDisposable<typeof President | null>(
    `/presidents/${number}`,
  );
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', 'Root.president');
      cancel();
    },
  ];
});

export const predecessorOf = iso(`
  field Root.predecessor(number: Int) to President @disposable
`)(({ parameters: [number] }) => {
  const [wrapper, cancel] = fetchDisposable<typeof President | null>(
    `/presidents/${number}/predecessor`,
  );
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', 'Root.predecessor');
      cancel();
    },
  ];
});

export const successorOf = iso(`
  field Root.successor(number: Int) to President @disposable
`)(({ parameters: [number] }) => {
  const [wrapper, cancel] = fetchDisposable<typeof President | null>(
    `/presidents/${number}/successor`,
  );
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', 'Root.successor');
      cancel();
    },
  ];
});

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

const requestFirstPresidents = (first: number) =>
  fetchDisposable<Page<typeof President>>(`/presidents?first=${first}`);

const requestPresidentsAfter = (first: number) => (after: Cursor) =>
  fetchDisposable<Page<typeof President>>(
    `/presidents?after=${after}&first=${first}`,
  );

export const presidents = iso(`
  field Root.presidents(first: Int) to President @disposable
`)(({ parameters: [first] }) => {
  const [wrapper, cancel] = requestFirstPresidents(first);
  return [
    promisedFirstPage(wrapper),
    function cleanup() {
      log('destroying', 'Root.presidents');
      cancel();
    },
  ];
});

export const presidentsLink = iso(`
  field Root.presidentsLink(first: Int) to President @disposable {
    presidents(first)
  }
`)(({ data, parameters: [first] }) => [
  paginated(
    data.presidents,
    () => requestFirstPresidents(first),
    requestPresidentsAfter(first),
  ),
  function cleanup() {
    log('destroying', 'Root.presidentsLink');
  },
]);
