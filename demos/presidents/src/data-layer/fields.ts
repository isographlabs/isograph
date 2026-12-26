import { applyDirectly } from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type { Connection, Option, Term } from '../__isograph/types';
import { log } from '../log';
import { favorite } from '../storage';
import { createCell } from './cell';
import { fetchWithCache } from './fetchCache';
import { promisedRecord, promisedRecords } from './promisedRecord';
import { sendRequest } from './request';

export const isFavorite = iso(`
  field President.isFavorite @description(
    "Both terms of the same president share one favorite."
  )
`)(({ self }) => {
  log('constructing', `President(${self.name}).isFavorite`);
  return favorite(self.id);
});

export const zoomLevels = [1, 1.5, 2, 2.5, 3] as const;

export const zoom = iso(`
  field President.zoom @description(
    "Reopening the portrait restores its original size."
  )
`)(({ self }) => {
  log('constructing', `President(${self.name}).zoom`);
  return createCell<(typeof zoomLevels)[number]>(1);
});

export const number = iso(`
  field Term.number to TermNumber @description(
    "Washington is 1. The two Cleveland presidencies are 22 and 24."
  )
`)(({ self }) => {
  log('constructing', `Term(${self.number}).number`);
  return applyDirectly(self.number);
});

export const name = iso(`
  field President.name to Name @description(
    "The gallery and browser tab use the same name."
  )
`)(({ self }) => {
  log('constructing', `President(${self.name}).name`);
  return applyDirectly(self.name);
});

export const president = iso(`
  field Term.president to President @description(
    "Cleveland held office as the 22nd and 24th president."
  )
`)(({ self }) => {
  log('constructing', `Term(${self.number}).president`);
  return applyDirectly(self.president);
});

export const yearsInOffice = iso(`
  field Term.yearsInOffice to String @description(
    "Washington’s term reads 1789–1797. Garfield’s reads 1881."
  )
`)(({ self: { start, end } }) => {
  log('constructing', `Term(${start}, ${end}).yearsInOffice`);
  const years = start === end ? String(start) : `${start}–${end}`;
  return applyDirectly(years);
});

export const termEnd = iso(`
  field Term.termEnd to TermEnd @description(
    "Winning reelection continues the same term in this collection."
  )
`)(({ self }) => {
  log('constructing', `Term(${self.number}).termEnd`);
  return applyDirectly(self.termEnd);
});

export const date = iso(`
  field Death.date to String @description(
    "Garfield died on September 19, 1881. Arthur took office the next day."
  )
`)(({ self }) => {
  log('constructing', `Death(${self.date}).date`);
  return applyDirectly(self.date);
});

export const successorName = iso(`
  field Death.successorName to Name @description(
    "The vice president who took office."
  )
`)(({ self }) => {
  log('constructing', `Death(${self.date}).successorName`);
  return applyDirectly(self.successorName);
});

export const reason = iso(`
  field Death.reason to DeathReason @description(
    "Garfield died from a gunshot wound more than two months after the shooting."
  )
`)(({ self }) => {
  log('constructing', `Death(${self.date}).reason`);
  return applyDirectly(self.reason);
});

export const assassin = iso(`
  field Assassination.assassin to Name @description(
    "The person who shot the president."
  )
`)(({ self }) => {
  log('constructing', `Assassination(${self.assassin}).assassin`);
  return applyDirectly(self.assassin);
});

export const medicalReason = iso(`
  field Medical.reason to String @description(
    "Harding’s cause of death appears as “Likely a heart attack”."
  )
`)(({ self }) => {
  log('constructing', `Medical(${self.reason}).reason`);
  return applyDirectly(self.reason);
});

export const effectiveDate = iso(`
  field Resignation.effectiveDate to String @description(
    "The resignation took effect the day after Nixon announced it."
  )
`)(({ self }) => {
  log('constructing', `Resignation(${self.effectiveDate}).effectiveDate`);
  return applyDirectly(self.effectiveDate);
});

export const letterUrl = iso(`
  field Resignation.letterUrl to String @description(
    "The National Archives hosts a scan of the signed letter."
  )
`)(({ self }) => {
  log('constructing', `Resignation(${self.effectiveDate}).letterUrl`);
  return applyDirectly(self.letterUrl);
});

export const portraitUrl = iso(`
  field President.portraitUrl to String @description(
    "The URL points to the WebP portrait bundled with the demo."
  )
`)(({ self }) => {
  log('constructing', `President(${self.name}).portraitUrl`);
  return applyDirectly(self.portraitUrl);
});

export const portraitCredit = iso(`
  field President.portraitCredit to String @description(
    "The credit gives the artist and, when known, the date of the portrait."
  )
`)(({ self }) => {
  log('constructing', `President(${self.name}).portraitCredit`);
  return applyDirectly(self.portraitCredit);
});

export const funFact = iso(`
  field President.funFact @disposable @description(
    "Each construction sends its own request, unless the fetch cache is on."
  )
`)(({ self }) => {
  const subject = `President(${self.name}).funFact`;
  log('constructing', subject);
  const [request, cancel] = sendRequest<string>(
    `/fun-fact?${new URLSearchParams({ id: self.id })}`,
  );
  return [
    request,
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});

export const birthplace = iso(`
  field President.birthplace @disposable @description(
    "Each construction sends its own request, unless the fetch cache is on."
  )
`)(({ self }) => {
  const subject = `President(${self.name}).birthplace`;
  log('constructing', subject);
  const [request, cancel] = sendRequest<string>(
    `/birthplace?${new URLSearchParams({ id: self.id })}`,
  );
  return [
    request,
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});

type Facts = { readonly birthplace: string; readonly funFact: string };

export const facts = iso(`
  field President.facts @disposable @description(
    "One request returns the birthplace and the fun fact."
  )
`)(({ self }) => {
  const subject = `President(${self.name}).facts`;
  log('constructing', subject);
  const [request, cancel] = sendRequest<Facts>(
    `/facts?${new URLSearchParams({ id: self.id })}`,
  );
  return [
    request,
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});

export const asString = iso(`
  field Name.asString to String @description(
    "Converting a Name to a String leaves the text unchanged."
  )
`)(({ self }) => {
  log('constructing', `Name(${JSON.stringify(self)}).asString`);
  return applyDirectly(self);
});

export const uppercase = iso(`
  field String.uppercase to String @description(
    "The conversion ignores the browser’s language setting."
  )
`)(({ self }) => {
  log('constructing', `String(${JSON.stringify(self)}).uppercase`);
  const uppercased = self.toUpperCase();
  return applyDirectly(uppercased);
});

export const luckyNumber = iso(`
  field<T> T.luckyNumber @description(
    "Picked once for each record, so it stays the same while the page is open."
  )
`)(() => {
  log('constructing', 'luckyNumber');
  return Math.floor(Math.random() * 100);
});

export const terms = iso(`
  field Root.terms(ids: Array<PresidentId>) to Term @disposable @description(
    "One request returns each president’s first term in presidential order."
  )
`)(({ parameters: [ids] }) => {
  const subject = `Root.terms([${ids.join(', ')}])`;
  log('constructing', subject);
  const query = new URLSearchParams(ids.map((id) => ['id', id]));
  const [wrapper, cancel] = fetchWithCache<ReadonlyArray<Term>>(
    `/terms?${query}`,
  );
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
  ) to Connection<Term> @disposable @description(
    "The terms after the cursor. None starts with Washington."
  )
`)(({ parameters: [first, after] }) => {
  const subject = `Root.presidentsConnection(${first}, ${after.value})`;
  log('constructing', subject);
  const query = new URLSearchParams({
    ...(after.value == null ? {} : { after: after.value }),
    first: String(first),
  });
  const [wrapper, cancel] = fetchWithCache<Connection<Term>>(`/terms?${query}`);
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});

export const term = iso(`
  field Root.term(
    termNumber: TermNumber
  ) to Option<Term> @disposable @description(
    "The demo ends with Nixon (37). Looking up 38 returns None."
  )
`)(({ parameters: [termNumber] }) => {
  const subject = `Root.term(${termNumber})`;
  log('constructing', subject);
  const [wrapper, cancel] = fetchWithCache<Option<Term>>(
    `/terms/${termNumber}`,
  );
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
    termNumber: TermNumber @description("The term whose neighbor is returned.")
    side: Neighbor
  ) to Option<Term> @disposable @description(
    "The demo returns None before Washington and after Nixon."
  )
`)(({ parameters: [termNumber, side] }) => {
  const subject = `Root.neighbor(${termNumber}, ${side.kind})`;
  log('constructing', subject);
  const path =
    side.kind === 'Neighbor.Predecessor' ? 'predecessor' : 'successor';
  const [wrapper, cancel] = fetchWithCache<Option<Term>>(
    `/terms/${termNumber}/${path}`,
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
  field Term.predecessor to Option<Term> @disposable @description(
    "Washington has no predecessor, so the lookup returns None."
  ) {
    number
  }
`)(({ data }) => {
  const termNumber = data.getUnsafe().number;
  const subject = `Term(${termNumber}).predecessor`;
  log('constructing', subject);
  const [wrapper, cancel] = fetchWithCache<Option<Term>>(
    `/terms/${termNumber}/predecessor`,
  );
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});
