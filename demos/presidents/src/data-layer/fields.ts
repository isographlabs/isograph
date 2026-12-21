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
  "Washington was the first president. Cleveland was both the 22nd and 24th."
`)(({ self }) => {
  log('constructing', 'President.number');
  return applyDirectly(self.number, self.number);
});

export const name = iso(`
  field President.name to Name
  "The display name includes initials when the almanack lists them."
`)(({ self }) => {
  log('constructing', 'President.name');
  return applyDirectly(self.name, self.name);
});

export const term = iso(`
  field President.term to Term
  "Consecutive terms share one date range."
`)(({ self }) => {
  log('constructing', 'President.term');
  return applyDirectly(self.term, self.term);
});

export const portraitUrl = iso(`
  field President.portraitUrl to String
  "The browser loads the WebP image from this address."
`)(({ self }) => {
  log('constructing', 'President.portraitUrl');
  return applyDirectly(self.portraitUrl, self.portraitUrl);
});

export const portraitCredit = iso(`
  field President.portraitCredit to String
  "The credit identifies the artist and gives the date when known."
`)(({ self }) => {
  log('constructing', 'President.portraitCredit');
  return applyDirectly(self.portraitCredit, self.portraitCredit);
});

export const asString = iso(`
  field Name.asString to String
  "String operations use the original capitalization of the name."
`)(({ self }) => {
  log('constructing', 'Name.asString');
  return applyDirectly(self, self);
});

export const uppercase = iso(`
  field String.uppercase to String
  "The conversion uses Unicode casing rules without a specific locale."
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
  field Root.president(
    number: Number,
  ) to President @disposable
  "The almanack covers presidencies 1 through 37."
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
  field Root.neighbor(
    number: Number,
    side: Neighbor,
  ) to President @disposable
  "The lookup returns null when the chosen direction leads past either end."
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
  "The succession ends with George Washington, whose predecessor is null."
  {
    number,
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
