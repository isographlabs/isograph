import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  applyDirectly,
  brand,
  mapPromiseWrapper,
  type PromiseWrapper,
} from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type { President, Term } from '../__isograph/types';
import { log } from '../log';
import { fetchDisposable } from './fakeEndpoint';
import { promisedRecord } from './promisedRecord';

export const number = iso(`
  field President.number to Number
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

export const term = iso(`
  field President.term to Term
`)(({ self }) => {
  log('constructing', 'President.term');
  return applyDirectly(self.term, self.term);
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

function fetchPresident(
  url: string,
): ItemCleanupPair<PromiseWrapper<President | null>> {
  const [wrapper, cancel] = fetchDisposable(url);
  return [
    mapPromiseWrapper(wrapper, (body) =>
      body == null
        ? null
        : {
            ...body,
            term: brand<Term>({ kind: 'Term', ...body.term }),
          },
    ),
    cancel,
  ];
}

export const president = iso(`
  field Root.president(number: Number) to President @disposable
`)(({ parameters: [number] }) => {
  const [wrapper, cancel] = fetchPresident(`/presidents/${number}`);
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', 'Root.president');
      cancel();
    },
  ];
});

export const predecessorOf = iso(`
  field Root.predecessor(number: Number) to President @disposable
`)(({ parameters: [number] }) => {
  const [wrapper, cancel] = fetchPresident(`/presidents/${number}/predecessor`);
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', 'Root.predecessor');
      cancel();
    },
  ];
});

export const successorOf = iso(`
  field Root.successor(number: Number) to President @disposable
`)(({ parameters: [number] }) => {
  const [wrapper, cancel] = fetchPresident(`/presidents/${number}/successor`);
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
  const [wrapper, cancel] = fetchPresident(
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
