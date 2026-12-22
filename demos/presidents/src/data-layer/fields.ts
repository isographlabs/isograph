import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  applyDirectly,
  brand,
  createValue,
  mapPromiseWrapper,
  type PromiseWrapper,
} from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type {
  Name,
  Option,
  President,
  Term,
  TermNumber,
  Year,
} from '../__isograph/types';
import { log } from '../log';
import { favorite } from '../storage';
import {
  type FakePresident,
  fetchDisposable,
  fetchPresidents,
} from './fakeEndpoint';
import { promisedRecord, promisedRecords } from './promisedRecord';

export const isFavorite = iso(`
  field President.isFavorite
  "Both terms of the same president share one favorite."
`)(({ self }) => {
  log('constructing', `President(${self.name}).isFavorite`);
  return favorite(self.id);
});

export const zoomLevels = [1, 1.5, 2, 2.5, 3] as const;

export const zoom = iso(`
  field President.zoom
  "Reopening the portrait restores its original size."
`)(({ self }) => {
  log('constructing', `President(${self.name}).zoom`);
  return createValue<(typeof zoomLevels)[number]>(1);
});

export const number = iso(`
  field Term.number to TermNumber
  "Washington is 1. The two Cleveland presidencies are 22 and 24."
`)(({ self }) => {
  log('constructing', `Term(${self.number}).number`);
  return applyDirectly(self.number, self.number);
});

export const name = iso(`
  field President.name to Name
  "The gallery and browser tab use the same name."
`)(({ self }) => {
  log('constructing', `President(${self.name}).name`);
  return applyDirectly(self.name, self.name);
});

export const president = iso(`
  field Term.president to President
  "Cleveland held office as the 22nd and 24th president."
`)(({ self }) => {
  log('constructing', `Term(${self.number}).president`);
  return applyDirectly(self.president, self.president);
});

export const yearsInOffice = iso(`
  field Term.yearsInOffice to String
  "Washington’s term reads 1789–1797. Garfield’s reads 1881."
`)(({ self: { start, end } }) => {
  log('constructing', `Term(${start}, ${end}).yearsInOffice`);
  const years = start === end ? String(start) : `${start}–${end}`;
  return applyDirectly(years, years);
});

export const portraitUrl = iso(`
  field President.portraitUrl to String
  "The URL points to the WebP portrait bundled with the demo."
`)(({ self }) => {
  log('constructing', `President(${self.name}).portraitUrl`);
  return applyDirectly(self.portraitUrl, self.portraitUrl);
});

export const portraitCredit = iso(`
  field President.portraitCredit to String
  "The credit gives the artist and, when known, the date of the portrait."
`)(({ self }) => {
  log('constructing', `President(${self.name}).portraitCredit`);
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

function termFromResponse(body: FakePresident): Term {
  return brand<Term>({
    number: brand<TermNumber>(body.number),
    start: brand<Year>(body.term.start),
    end: brand<Year>(body.term.end),
    president: brand<President>({
      id: body.id,
      name: brand<Name>(body.name),
      portraitUrl: body.portraitUrl,
      portraitCredit: body.portraitCredit,
    }),
  });
}

function fetchPresident(
  url: string,
): ItemCleanupPair<PromiseWrapper<Option<Term>>> {
  const [wrapper, cancel] = fetchDisposable(url);
  return [
    mapPromiseWrapper(wrapper, (body) =>
      body == null
        ? brand<Option<Term>>({ kind: 'Option.None', value: null })
        : brand<Option<Term>>({
            kind: 'Option.Some',
            value: termFromResponse(body),
          }),
    ),
    cancel,
  ];
}

export const terms = iso(`
  field Root.terms(ids: Array<PresidentId>) to Term @disposable
  "One request returns each president’s first term in presidential order."
`)(({ parameters: [ids] }) => {
  const subject = `Root.terms([${ids.join(', ')}])`;
  log('constructing', subject);
  const [wrapper, cancel] = fetchPresidents(ids);
  return [
    promisedRecords(
      mapPromiseWrapper(wrapper, (rows) => rows.map(termFromResponse)),
    ),
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});

export const term = iso(`
  field Root.term(number: TermNumber) to Option<Term> @disposable
  "The demo ends with Nixon (37). Looking up 38 returns None."
`)(({ parameters: [number] }) => {
  const subject = `Root.term(${number})`;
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
    number: TermNumber
    side: Neighbor
  ) to Option<Term> @disposable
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
  field Term.predecessor to Option<Term> @disposable
  "Washington has no predecessor, so the lookup returns None."
  {
    number
  }
`)(({ data }) => {
  const subject = `Term(${data.number}).predecessor`;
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
