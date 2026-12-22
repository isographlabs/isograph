import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  applyDirectly,
  brand,
  mapPromiseWrapper,
  type PromiseWrapper,
} from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type { Name, Option, President, Term } from '../__isograph/types';
import { log } from '../log';
import { fetchDisposable } from './fakeEndpoint';
import { promisedRecord } from './promisedRecord';

export const number = iso(`
  field President.number to Number
  "Washington is 1. The two Cleveland presidencies are 22 and 24."
`)(({ self }) => {
  log('constructing', `President(${self.number}).number`);
  return applyDirectly(self.number, self.number);
});

export const name = iso(`
  field President.name to Name
  "The gallery and browser tab use the same name."
`)(({ self }) => {
  log('constructing', `President(${self.number}).name`);
  return applyDirectly(self.name, self.name);
});

export const term = iso(`
  field President.term to Term
  "Washington’s two terms share a single range, 1789–1797."
`)(({ self }) => {
  log('constructing', `President(${self.number}).term`);
  return applyDirectly(self.term, self.term);
});

export const portraitUrl = iso(`
  field President.portraitUrl to String
  "The URL points to the WebP portrait bundled with the demo."
`)(({ self }) => {
  log('constructing', `President(${self.number}).portraitUrl`);
  return applyDirectly(self.portraitUrl, self.portraitUrl);
});

export const portraitCredit = iso(`
  field President.portraitCredit to String
  "The credit gives the artist and, when known, the date of the portrait."
`)(({ self }) => {
  log('constructing', `President(${self.number}).portraitCredit`);
  return applyDirectly(self.portraitCredit, self.portraitCredit);
});

export const asString = iso(`
  field Name.asString to String
  "Converting a Name to a String leaves the text unchanged."
`)(({ self }) => {
  log('constructing', `Name(${JSON.stringify(self)}).asString`);
  return applyDirectly(self, self);
});

export const uppercase = iso(`
  field String.uppercase to String
  "The conversion ignores the browser’s language setting."
`)(({ self }) => {
  log('constructing', `String(${JSON.stringify(self)}).uppercase`);
  const uppercased = self.toUpperCase();
  return applyDirectly(uppercased, uppercased);
});

export const asSome = iso(`
  field Option<President>.asSome to President
  "Only a successful lookup has a president to select fields on."
`)(({ self }) => {
  const president = self.value;
  log('constructing', `Option(${president?.number ?? 'None'}).asSome`);
  return {
    noSelectionSet: () => president,
    mergedSelectionSet: <C>(
      construct: (record: President) => ItemCleanupPair<C>,
    ): ItemCleanupPair<C | null> =>
      president == null ? [null, () => {}] : construct(president),
    readerSelectionSet: <C, T extends object>(
      constructed: C | null,
      read: (record: C) => T,
    ) => (constructed == null ? null : read(constructed)),
  };
});

function fetchPresident(
  url: string,
): ItemCleanupPair<PromiseWrapper<Option<President>>> {
  const [wrapper, cancel] = fetchDisposable(url);
  return [
    mapPromiseWrapper(wrapper, (body) =>
      body == null
        ? brand<Option<President>>({ kind: 'Option.None', value: null })
        : brand<Option<President>>({
            kind: 'Option.Some',
            value: brand<President>({
              ...body,
              name: brand<Name>(body.name),
              term: brand<Term>(body.term),
            }),
          }),
    ),
    cancel,
  ];
}

export const president = iso(`
  field Root.president(number: Number) to Option<President> @disposable
  "The demo ends with Nixon (37). Looking up 38 returns None."
`)(({ parameters: [number] }) => {
  const subject = `Root.president(${number})`;
  log('constructing', subject);
  const [wrapper, cancel] = fetchPresident(`/presidents/${number}`);
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});

export const neighbor = iso(`
  field Root.neighbor(
    number: Number
    side: Neighbor
  ) to Option<President> @disposable
  "The demo returns None before Washington and after Nixon."
`)(({ parameters: [number, side] }) => {
  const subject = `Root.neighbor(${number}, ${side.kind})`;
  log('constructing', subject);
  const path =
    side.kind === 'Neighbor.Predecessor' ? 'predecessor' : 'successor';
  const [wrapper, cancel] = fetchPresident(`/presidents/${number}/${path}`);
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});

export const predecessor = iso(`
  field President.predecessor to Option<President> @disposable
  "Washington has no predecessor, so the lookup returns None."
  {
    number
  }
`)(({ data }) => {
  const subject = `President(${data.number}).predecessor`;
  log('constructing', subject);
  const [wrapper, cancel] = fetchPresident(
    `/presidents/${data.number}/predecessor`,
  );
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});
