import {
  applyDirectly,
  mapPromiseWrapper,
  wrapPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type { Connection, Option, President, Term } from '../__isograph/types';
import { log } from '../log';
import { favorite } from '../storage';
import { createCell } from './cell';
import { promisedRecord, promisedRecords } from './promisedRecord';
import { sendRequest } from './request';

export const isFavorite = iso(`
  field President.isFavorite @description(
    "Both terms of the same president share one favorite."
  )
`)(({ self }) => {
  log('constructing', `President(${self}).isFavorite`);
  return favorite(self);
});

export const zoomLevels = [1, 1.5, 2, 2.5, 3] as const;

export const zoom = iso(`
  field President.zoom @description(
    "Reopening the portrait restores its original size."
  )
`)(({ self }) => {
  log('constructing', `President(${self}).zoom`);
  return createCell<(typeof zoomLevels)[number]>(1);
});

export const yearsInOffice = iso(`
  field Term.yearsInOffice to String @description(
    "Washington’s term reads 1789–1797. Garfield’s reads 1881."
  ) {
    start
    end
  }
`)(({ data }) => {
  const { start, end } = data.getUnsafe();
  log('constructing', `Term(${start}, ${end}).yearsInOffice`);
  const years = start === end ? String(start) : `${start}–${end}`;
  return applyDirectly(years);
});

export const funFact = iso(`
  field President.funFact(
    cache: ResponseCache @global
  ) @disposable @description(
    "Each construction sends its own request, unless the fetch cache is on."
  )
`)(({ parameters: { cache }, self }) => {
  const subject = `President(${self}).funFact`;
  log('constructing', subject);
  const [request, cancel] = sendRequest<string>(cache, `/fun-fact?id=${self}`);
  return [
    request,
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});

export const birthplace = iso(`
  field President.birthplace(
    cache: ResponseCache @global
  ) @disposable @description(
    "Each construction sends its own request, unless the fetch cache is on."
  )
`)(({ parameters: { cache }, self }) => {
  const subject = `President(${self}).birthplace`;
  log('constructing', subject);
  const [request, cancel] = sendRequest<string>(
    cache,
    `/birthplace?id=${self}`,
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
  field President.facts(cache: ResponseCache @global) @disposable @description(
    "One request returns the birthplace and the fun fact."
  )
`)(({ parameters: { cache }, self }) => {
  const subject = `President(${self}).facts`;
  log('constructing', subject);
  const [request, cancel] = sendRequest<Facts>(cache, `/facts?id=${self}`);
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

export const fetchPresidentWithId = iso(`
  field PresidentId.fetch(
    cache: ResponseCache @global
  ) to President @disposable @description(
    "One request returns the president and his terms."
  )
`)(({ parameters: { cache }, self }) => {
  const subject = `PresidentId(${self}).fetch`;
  log('constructing', subject);
  const [wrapper, cancel] = cache.fetch<President>(`/presidents/${self}`);
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});

export const fetchPresident = iso(`
  field PresidentRef.fetch to President @description(
    "Only an ID sends a request. A record is there at once."
  ) {
    when Id {
      fetch
    }
  }
`)(({ data, self }) => {
  log('constructing', `${self.kind}.fetch`);
  return promisedRecord(
    self.kind === 'PresidentRef.Record'
      ? wrapResolvedValue(self.value)
      : // `Id` is not null when `self.kind` is `PresidentRef.Id`.
        data.getUnsafe().Id!.fetch,
  );
});

export const fetchTermWithId = iso(`
  field TermId.fetch(
    cache: ResponseCache @global
  ) to Term @disposable @description(
    "The promise rejects if no term has the ID, such as 38."
  )
`)(({ parameters: { cache }, self }) => {
  const subject = `TermId(${self}).fetch`;
  log('constructing', subject);
  const [wrapper, cancel] = cache.fetch<Option<Term>>(`/terms/${self}`);
  return [
    promisedRecord(
      wrapPromise(
        wrapper.promise.then(({ value }) => {
          if (value == null) throw new Error(`There is no term ${self}.`);
          return value;
        }),
      ),
    ),
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});

export const fetchTerm = iso(`
  field TermRef.fetch to Term @description(
    "Only an ID sends a request. A record is there at once."
  ) {
    when Id {
      fetch
    }
  }
`)(({ data, self }) => {
  log('constructing', `${self.kind}.fetch`);
  return promisedRecord(
    self.kind === 'TermRef.Record'
      ? wrapResolvedValue(self.value)
      : // `Id` is not null when `self.kind` is `TermRef.Id`.
        data.getUnsafe().Id!.fetch,
  );
});

export const presidents = iso(`
  field Root.presidents(
    ids: Array<PresidentId>
    cache: ResponseCache @global
  ) to President @disposable @description(
    "The endpoint returns everyone, and only the presidents with these IDs stay."
  )
`)(({ parameters: { ids, cache } }) => {
  const subject = `Root.presidents([${ids.join(', ')}])`;
  log('constructing', subject);
  const [wrapper, cancel] =
    cache.fetch<ReadonlyArray<President>>('/presidents');
  return [
    promisedRecords(
      mapPromiseWrapper(wrapper, (everyone) =>
        everyone.filter(({ id }) => ids.includes(id)),
      ),
    ),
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
    cache: ResponseCache @global
  ) to Connection<Term> @disposable @description(
    "The terms after the cursor. None starts with Washington."
  )
`)(({ parameters: { first, after, cache } }) => {
  const subject = `Root.presidentsConnection(${first}, ${after.value})`;
  log('constructing', subject);
  const query = new URLSearchParams({
    ...(after.value == null ? {} : { after: after.value }),
    first: String(first),
  });
  const [wrapper, cancel] = cache.fetch<Connection<Term>>(`/terms?${query}`);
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
    termId: TermId
    cache: ResponseCache @global
  ) to Option<Term> @disposable @description(
    "The demo ends with Nixon (37). Looking up 38 returns None."
  )
`)(({ parameters: { termId, cache } }) => {
  const subject = `Root.term(${termId})`;
  log('constructing', subject);
  const [wrapper, cancel] = cache.fetch<Option<Term>>(`/terms/${termId}`);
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
    termId: TermId @description("The term whose neighbor is returned.")
    side: Neighbor
    cache: ResponseCache @global
  ) to Option<Term> @disposable @description(
    "The demo returns None before Washington and after Nixon."
  )
`)(({ parameters: { termId, side, cache } }) => {
  const subject = `Root.neighbor(${termId}, ${side.kind})`;
  log('constructing', subject);
  const path =
    side.kind === 'Neighbor.Predecessor' ? 'predecessor' : 'successor';
  const [wrapper, cancel] = cache.fetch<Option<Term>>(
    `/terms/${termId}/${path}`,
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
  field Term.predecessor(
    cache: ResponseCache @global
  ) to Option<Term> @disposable @description(
    "Washington has no predecessor, so the lookup returns None."
  )
`)(({ parameters: { cache }, self }) => {
  const subject = `Term(${self}).predecessor`;
  log('constructing', subject);
  const [wrapper, cancel] = cache.fetch<Option<Term>>(
    `/terms/${self}/predecessor`,
  );
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});
