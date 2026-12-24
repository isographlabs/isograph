import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  applyDirectly,
  brand,
  createCell,
  mapPromiseWrapper,
  type PromiseWrapper,
} from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type {
  Connection,
  Cursor,
  Edge,
  Option,
  PageInfo,
  President,
} from '../__isograph/types';
import { log } from '../log';
import { favorite } from '../storage';
import {
  type FakeConnection,
  fetchBirthplace,
  fetchConnection,
  fetchDisposable,
  fetchFacts,
  fetchFunFact,
  fetchPresidents,
} from './fakeEndpoint';
import { promisedRecord, promisedRecords } from './promisedRecord';

export const isFavorite = iso(`
  field President.isFavorite
  "The browser remembers the favorites."
`)(({ self }) => {
  log('constructing', `President(${self.name}).isFavorite`);
  return favorite(self.number);
});

export const zoomLevels = [1, 1.5, 2, 2.5, 3] as const;

export const zoom = iso(`
  field President.zoom
  "Reopening the portrait restores its original size."
`)(({ self }) => {
  log('constructing', `President(${self.name}).zoom`);
  return createCell<(typeof zoomLevels)[number]>(1);
});

export const number = iso(`
  field President.number to PresidentNumber
`)(({ self }) => {
  log('constructing', `President(${self.name}).number`);
  return applyDirectly(self.number);
});

export const name = iso(`
  field President.name to Name
  "The gallery and browser tab use the same name."
`)(({ self }) => {
  log('constructing', `President(${self.name}).name`);
  return applyDirectly(self.name);
});

export const yearsInOffice = iso(`
  field President.yearsInOffice to String
  "Washington’s years read 1789–1797. Garfield’s read 1881."
`)(({ self: { name, start, end } }) => {
  log('constructing', `President(${name}).yearsInOffice`);
  const years = start === end ? String(start) : `${start}–${end}`;
  return applyDirectly(years);
});

export const termEnd = iso(`
  field President.termEnd to TermEnd
`)(({ self }) => {
  log('constructing', `President(${self.name}).termEnd`);
  return applyDirectly(self.termEnd);
});

export const date = iso(`
  field Death.date to String
  "Garfield died on September 19, 1881. Arthur took office the next day."
`)(({ self }) => {
  log('constructing', `Death(${self.date}).date`);
  return applyDirectly(self.date);
});

export const successorName = iso(`
  field Death.successorName to Name
  "The vice president who took office."
`)(({ self }) => {
  log('constructing', `Death(${self.date}).successorName`);
  return applyDirectly(self.successorName);
});

export const reason = iso(`
  field Death.reason to DeathReason
  "Garfield died from a gunshot wound more than two months after the shooting."
`)(({ self }) => {
  log('constructing', `Death(${self.date}).reason`);
  return applyDirectly(self.reason);
});

export const assassin = iso(`
  field Assassination.assassin to Name
  "The person who shot the president."
`)(({ self }) => {
  log('constructing', `Assassination(${self.assassin}).assassin`);
  return applyDirectly(self.assassin);
});

export const medicalReason = iso(`
  field Medical.reason to String
  "Harding’s cause of death appears as “Likely a heart attack”."
`)(({ self }) => {
  log('constructing', `Medical(${self.reason}).reason`);
  return applyDirectly(self.reason);
});

export const effectiveDate = iso(`
  field Resignation.effectiveDate to String
  "The resignation took effect the day after Nixon announced it."
`)(({ self }) => {
  log('constructing', `Resignation(${self.effectiveDate}).effectiveDate`);
  return applyDirectly(self.effectiveDate);
});

export const letterUrl = iso(`
  field Resignation.letterUrl to String
  "The National Archives hosts a scan of the signed letter."
`)(({ self }) => {
  log('constructing', `Resignation(${self.effectiveDate}).letterUrl`);
  return applyDirectly(self.letterUrl);
});

export const portraitUrl = iso(`
  field President.portraitUrl to String
  "The URL points to the WebP portrait bundled with the demo."
`)(({ self }) => {
  log('constructing', `President(${self.name}).portraitUrl`);
  return applyDirectly(self.portraitUrl);
});

export const portraitCredit = iso(`
  field President.portraitCredit to String
  "The credit gives the artist and, when known, the date of the portrait."
`)(({ self }) => {
  log('constructing', `President(${self.name}).portraitCredit`);
  return applyDirectly(self.portraitCredit);
});

export const funFact = iso(`
  field President.funFact @disposable
  "Each construction sends its own request."
`)(({ self }) => {
  const subject = `President(${self.name}).funFact`;
  log('constructing', subject);
  const [wrapper, cancel] = fetchFunFact(self.number);
  return [
    wrapper,
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});

export const birthplace = iso(`
  field President.birthplace @disposable
  "Each construction sends its own request."
`)(({ self }) => {
  const subject = `President(${self.name}).birthplace`;
  log('constructing', subject);
  const [wrapper, cancel] = fetchBirthplace(self.number);
  return [
    wrapper,
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});

export const facts = iso(`
  field President.facts @disposable
  "One request returns the birthplace and the fun fact."
`)(({ self }) => {
  const subject = `President(${self.name}).facts`;
  log('constructing', subject);
  const [wrapper, cancel] = fetchFacts(self.number);
  return [
    wrapper,
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});

export const asString = iso(`
  field Name.asString to String
  "Converting a Name to a String leaves the text unchanged."
`)(({ self }) => {
  log('constructing', `Name(${JSON.stringify(self)}).asString`);
  return applyDirectly(self);
});

export const uppercase = iso(`
  field String.uppercase to String
  "The conversion ignores the browser’s language setting."
`)(({ self }) => {
  log('constructing', `String(${JSON.stringify(self)}).uppercase`);
  const uppercased = self.toUpperCase();
  return applyDirectly(uppercased);
});

function cursorFromResponse(cursor: string | null): Option<Cursor> {
  return brand<Option<Cursor>>(
    cursor == null
      ? { kind: 'Option.None', value: null }
      : { kind: 'Option.Some', value: brand<Cursor>(cursor) },
  );
}

function connectionFromResponse(body: FakeConnection): Connection<President> {
  return brand<Connection<President>>({
    edges: body.edges.map(({ cursor, node }) =>
      brand<Edge<President>>({
        cursor: brand<Cursor>(cursor),
        node,
      }),
    ),
    pageInfo: brand<PageInfo>({
      hasNextPage: body.pageInfo.hasNextPage,
      hasPreviousPage: body.pageInfo.hasPreviousPage,
      startCursor: cursorFromResponse(body.pageInfo.startCursor),
      endCursor: cursorFromResponse(body.pageInfo.endCursor),
    }),
  });
}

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
            value: body,
          }),
    ),
    cancel,
  ];
}

export const presidents = iso(`
  field Root.presidents(
    numbers: Array<PresidentNumber>
  ) to President @disposable
  "One request returns the presidents in presidential order."
`)(({ parameters: [numbers] }) => {
  const subject = `Root.presidents([${numbers.join(', ')}])`;
  log('constructing', subject);
  const [wrapper, cancel] = fetchPresidents(numbers);
  return [
    promisedRecords(wrapper),
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});

export const presidentsConnection = iso(`
  field Root.presidentsConnection(
    first: Number
    after: Option<Cursor>
  ) to Connection<President> @disposable
  "The presidents after the cursor. None starts with Washington."
`)(({ parameters: [first, after] }) => {
  const subject = `Root.presidentsConnection(${first}, ${after.value})`;
  log('constructing', subject);
  const [wrapper, cancel] = fetchConnection(first, after.value);
  return [
    promisedRecord(mapPromiseWrapper(wrapper, connectionFromResponse)),
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});

export const president = iso(`
  field Root.president(
    presidentNumber: PresidentNumber
  ) to Option<President> @disposable
  "The demo ends with Nixon (37). Looking up 38 returns None."
`)(({ parameters: [presidentNumber] }) => {
  const subject = `Root.president(${presidentNumber})`;
  log('constructing', subject);
  const [wrapper, cancel] = fetchPresident(`/presidents/${presidentNumber}`);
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
    presidentNumber: PresidentNumber
    side: Neighbor
  ) to Option<President> @disposable
  "The demo returns None before Washington and after Nixon."
`)(({ parameters: [presidentNumber, side] }) => {
  const subject = `Root.neighbor(${presidentNumber}, ${side.kind})`;
  log('constructing', subject);
  const path =
    side.kind === 'Neighbor.Predecessor' ? 'predecessor' : 'successor';
  const [wrapper, cancel] = fetchPresident(
    `/presidents/${presidentNumber}/${path}`,
  );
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
`)(({ self }) => {
  const subject = `President(${self.name}).predecessor`;
  log('constructing', subject);
  const [wrapper, cancel] = fetchPresident(
    `/presidents/${self.number}/predecessor`,
  );
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});
