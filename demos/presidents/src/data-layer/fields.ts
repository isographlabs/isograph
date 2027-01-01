import {
  applyDirectly,
  brand,
  createCell,
  mapCell,
  mapPromiseWrapper,
  wrapPromise,
  wrapResolvedValue,
} from '@isograph/runtime';
import { iso } from '../__isograph/iso';
import type {
  Connection,
  Facts,
  Option,
  President,
  PresidentList,
  SillyFood,
  SillyMood,
  Term,
} from '../__isograph/types';
import { log, logLifetime } from '../log';
import { favorite } from '../favorites';
import { loaded } from './latestRecord';

export const isFavorite = iso(`
  field President.isFavorite to Cell<Boolean> @description(
    "Both terms of the same president share one favorite."
  )
`)(({ self }) => {
  log('constructing', `President(${self}).isFavorite`);
  return applyDirectly(mapCell(favorite(self), (stored) => stored === 'true'));
});

export const toggleFavorite = iso(`
  field President.toggleFavorite
`)(({ self }) => {
  log('constructing', `President(${self}).toggleFavorite`);
  const stored = favorite(self);
  return () => stored.set(stored.getUnsafe() === 'true' ? 'false' : 'true');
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
  ) => {
    start
    end
  }
`)(({ data }) => {
  const { start, end } = data;
  log('constructing', `Term(${start}, ${end}).yearsInOffice`);
  const years = start === end ? String(start) : `${start}–${end}`;
  return applyDirectly(years);
});

export const funFact = iso(`
  field President.funFact(
    cache: ResponseCache @global
  ) to Cell<Async<Result<String>>> @disposable @description(
    "Each construction sends its own request, unless the fetch cache is on."
  )
`)(({ parameters: { cache }, self }) =>
  logLifetime(`President(${self}).funFact`, () => {
    const [wrapper, cancel] = cache.fetch<string>(`/fun-fact?id=${self}`);
    return [applyDirectly(loaded(wrapper)), cancel];
  }),
);

export const birthplace = iso(`
  field President.birthplace(
    cache: ResponseCache @global
  ) to Cell<Async<Result<String>>> @disposable @description(
    "Each construction sends its own request, unless the fetch cache is on."
  )
`)(({ parameters: { cache }, self }) =>
  logLifetime(`President(${self}).birthplace`, () => {
    const [wrapper, cancel] = cache.fetch<string>(`/birthplace?id=${self}`);
    return [applyDirectly(loaded(wrapper)), cancel];
  }),
);

export const facts = iso(`
  field President.facts(
    cache: ResponseCache @global
  ) to Cell<Async<Result<Facts>>> @disposable @description(
    "One request returns the birthplace and the fun fact."
  )
`)(({ parameters: { cache }, self }) =>
  logLifetime(`President(${self}).facts`, () => {
    const [wrapper, cancel] = cache.fetch<Facts>(`/facts?id=${self}`);
    return [applyDirectly(loaded(wrapper)), cancel];
  }),
);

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
  ) to Cell<Async<Result<President>>> @disposable @description(
    "One request returns the president and his terms."
  )
`)(({ parameters: { cache }, self }) =>
  logLifetime(`PresidentId(${self}).fetch`, () => {
    const [wrapper, cancel] = cache.fetch<President>(`/presidents/${self}`);
    return [applyDirectly(loaded(wrapper)), cancel];
  }),
);

export const fetchPresident = iso(`
  field PresidentRef.fetch to Cell<Async<Result<President>>> @description(
    "Only an ID sends a request. A record is there at once."
  ) => {
    when Id {
      fetch
    }
  }
`)(({ data, self }) => {
  log('constructing', `${self.kind}.fetch`);
  return applyDirectly(
    self.kind === 'PresidentRef.Record'
      ? loaded(wrapResolvedValue(self.value))
      : // `Id` is not null when `self.kind` is `PresidentRef.Id`.
        data.Id!.fetch,
  );
});

export const fetchTermWithId = iso(`
  field TermId.fetch(
    cache: ResponseCache @global
  ) to Cell<Async<Result<Term>>> @disposable @description(
    "The result is Err if no term has the ID, such as 38."
  )
`)(({ parameters: { cache }, self }) =>
  logLifetime(`TermId(${self}).fetch`, () => {
    const [wrapper, cancel] = cache.fetch<Option<Term>>(`/terms/${self}`);
    return [
      applyDirectly(
        loaded(
          wrapPromise(
            wrapper.promise.then(({ value }) => {
              if (value == null) throw new Error(`There is no term ${self}.`);
              return value;
            }),
          ),
        ),
      ),
      cancel,
    ];
  }),
);

export const fetchTerm = iso(`
  field TermRef.fetch to Cell<Async<Result<Term>>> @description(
    "Only an ID sends a request. A record is there at once."
  ) => {
    when Id {
      fetch
    }
  }
`)(({ data, self }) => {
  log('constructing', `${self.kind}.fetch`);
  return applyDirectly(
    self.kind === 'TermRef.Record'
      ? loaded(wrapResolvedValue(self.value))
      : // `Id` is not null when `self.kind` is `TermRef.Id`.
        data.Id!.fetch,
  );
});

export const presidents = iso(`
  field Root.presidents(
    ids: Array<PresidentId>
    cache: ResponseCache @global
  ) to Cell<Async<Result<PresidentList>>> @disposable @description(
    "The endpoint returns everyone, and only the presidents with these IDs stay."
  )
`)(({ parameters: { ids, cache } }) =>
  logLifetime(`Root.presidents([${ids.join(', ')}])`, () => {
    const [wrapper, cancel] =
      cache.fetch<ReadonlyArray<President>>('/presidents');
    return [
      applyDirectly(
        loaded(
          mapPromiseWrapper(wrapper, (everyone) =>
            brand<PresidentList>({
              presidents: everyone.filter(({ id }) => ids.includes(id)),
            }),
          ),
        ),
      ),
      cancel,
    ];
  }),
);

export const presidentsConnection = iso(`
  field Root.presidentsConnection(
    first: Number
    after: Option<Cursor>
    cache: ResponseCache @global
  ) to Cell<Async<Result<Connection<Term>>>> @disposable @description(
    "The terms after the cursor. None starts with Washington."
  )
`)(({ parameters: { first, after, cache } }) =>
  logLifetime(`Root.presidentsConnection(${first}, ${after.value})`, () => {
    const query = new URLSearchParams({
      ...(after.value == null ? {} : { after: after.value }),
      first: String(first),
    });
    const [wrapper, cancel] = cache.fetch<Connection<Term>>(`/terms?${query}`);
    return [applyDirectly(loaded(wrapper)), cancel];
  }),
);

export const term = iso(`
  field Root.term(
    termId: TermId
    cache: ResponseCache @global
  ) to Cell<Async<Result<Option<Term>>>> @disposable @description(
    "The demo ends with Nixon (37). Looking up 38 returns None."
  )
`)(({ parameters: { termId, cache } }) =>
  logLifetime(`Root.term(${termId})`, () => {
    const [wrapper, cancel] = cache.fetch<Option<Term>>(`/terms/${termId}`);
    return [applyDirectly(loaded(wrapper)), cancel];
  }),
);

export const neighbor = iso(`
  field Root.neighbor(
    termId: TermId @description("The term whose neighbor is returned.")
    side: Neighbor
    cache: ResponseCache @global
  ) to Cell<Async<Result<Option<Term>>>> @disposable @description(
    "The demo returns None before Washington and after Nixon."
  )
`)(({ parameters: { termId, side, cache } }) =>
  logLifetime(`Root.neighbor(${termId}, ${side.kind})`, () => {
    const path =
      side.kind === 'Neighbor.Predecessor' ? 'predecessor' : 'successor';
    const [wrapper, cancel] = cache.fetch<Option<Term>>(
      `/terms/${termId}/${path}`,
    );
    return [applyDirectly(loaded(wrapper)), cancel];
  }),
);

export const predecessor = iso(`
  field Term.predecessor(
    cache: ResponseCache @global
  ) to Cell<Async<Result<Option<Term>>>> @disposable @description(
    "Washington has no predecessor, so the lookup returns None."
  )
`)(({ parameters: { cache }, self }) =>
  logLifetime(`Term(${self}).predecessor`, () => {
    const [wrapper, cancel] = cache.fetch<Option<Term>>(
      `/terms/${self}/predecessor`,
    );
    return [applyDirectly(loaded(wrapper)), cancel];
  }),
);

export const mood = iso(`
  field SillyPet.mood to SillyMood<SillyFood> @description("How the pet feels.")
`)(({ self }) => {
  log('constructing', `SillyPet(${JSON.stringify(self.name)}).mood`);
  return applyDirectly(
    brand<SillyMood<SillyFood>>({
      kind: 'SillyMood.Hungry',
      value: brand<SillyFood>({ wants: 'a bone' }),
    }),
  );
});
