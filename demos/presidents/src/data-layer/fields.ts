import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  applyDirectly,
  brand,
  mapPromiseWrapper,
  type PromiseWrapper,
} from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type { Name, President, Term } from '../__isograph/types';
import { log } from '../log';
import { fetchDisposable } from './fakeEndpoint';
import { promisedRecord } from './promisedRecord';

export const number = iso(`
  field President.number to Number
  "Washington is 1. The two Cleveland presidencies are 22 and 24."
`)(({ self }) => {
  log('constructing', 'President.number');
  return applyDirectly(self.number, self.number);
});

export const name = iso(`
  field President.name to Name
  "The gallery and browser tab use this name, including middle initials."
`)(({ self }) => {
  log('constructing', 'President.name');
  return applyDirectly(self.name, self.name);
});

export const term = iso(`
  field President.term to Term
  "Washington’s two terms share a single range, 1789–1797."
`)(({ self }) => {
  log('constructing', 'President.term');
  return applyDirectly(self.term, self.term);
});

export const portraitUrl = iso(`
  field President.portraitUrl to String
  "The URL points to the WebP portrait bundled with the demo."
`)(({ self }) => {
  log('constructing', 'President.portraitUrl');
  return applyDirectly(self.portraitUrl, self.portraitUrl);
});

export const portraitCredit = iso(`
  field President.portraitCredit to String
  "The credit gives the artist and, when known, the date of the portrait."
`)(({ self }) => {
  log('constructing', 'President.portraitCredit');
  return applyDirectly(self.portraitCredit, self.portraitCredit);
});

export const asString = iso(`
  field Name.asString to String
  "Converting a Name to a String leaves the text unchanged."
`)(({ self }) => {
  log('constructing', 'Name.asString');
  return applyDirectly(self, self);
});

export const uppercase = iso(`
  field String.uppercase to String
  "JavaScript’s toUpperCase() uses the same rules in every locale."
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
        : brand<President>({
            ...body,
            name: brand<Name>(body.name),
            term: brand<Term>(body.term),
          }),
    ),
    cancel,
  ];
}

export const president = iso(`
  field Root.president(number: Number) to President @disposable
  "Numbers 1 through 37 select a presidency. Other numbers return null."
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

export const neighbor = iso(`
  field Root.neighbor(number: Number, side: Neighbor) to President @disposable
  "At either end of the collection, the missing neighbor returns null."
`)(({ parameters: [number, side] }) => {
  const path =
    side.kind === 'Neighbor.Predecessor' ? 'predecessor' : 'successor';
  const [wrapper, cancel] = fetchPresident(`/presidents/${number}/${path}`);
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', 'Root.neighbor');
      cancel();
    },
  ];
});

export const predecessor = iso(`
  field President.predecessor to President @disposable
  "Washington has no predecessor, so this returns null for him."
  {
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
