// A fake endpoint. The demo sends nothing over the network: `fetchDisposable`
// answers each request from the table below after a random delay, and writes
// the start and the end of each request to the demo's log.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { type PromiseWrapper, wrapPromise } from '@isograph/runtime';
import { log } from '../log';
import washington from './portraits/01-washington.webp';
import adams from './portraits/02-adams.webp';
import jefferson from './portraits/03-jefferson.webp';
import madison from './portraits/04-madison.webp';
import monroe from './portraits/05-monroe.webp';
import quincyAdams from './portraits/06-quincy-adams.webp';
import jackson from './portraits/07-jackson.webp';
import vanBuren from './portraits/08-van-buren.webp';
import buchanan from './portraits/15-buchanan.webp';
import lincoln from './portraits/16-lincoln.webp';
import mckinley from './portraits/25-mckinley.webp';
import roosevelt from './portraits/26-roosevelt.webp';

type FakePresident = {
  readonly number: number;
  readonly name: string;
  readonly yearsInOffice: string;
  readonly portraitUrl: string;
  readonly portraitCredit: string;
};

/**
 * The endpoint's collection: the first eight presidents, the four carved on
 * Mount Rushmore, and the predecessors of Abraham Lincoln and Theodore
 * Roosevelt. `CREDITS.md` lists the source of each portrait.
 */
const presidents: ReadonlyArray<FakePresident> = [
  {
    number: 1,
    name: 'George Washington',
    yearsInOffice: '1789–1797',
    portraitUrl: washington,
    portraitCredit: 'Painted by Gilbert Stuart in 1803',
  },
  {
    number: 2,
    name: 'John Adams',
    yearsInOffice: '1797–1801',
    portraitUrl: adams,
    portraitCredit: 'Painted by Gilbert Stuart, about 1800 to 1815',
  },
  {
    number: 3,
    name: 'Thomas Jefferson',
    yearsInOffice: '1801–1809',
    portraitUrl: jefferson,
    portraitCredit: 'Painted by Rembrandt Peale in 1800',
  },
  {
    number: 4,
    name: 'James Madison',
    yearsInOffice: '1809–1817',
    portraitUrl: madison,
    portraitCredit: 'Painted by John Vanderlyn in 1816',
  },
  {
    number: 5,
    name: 'James Monroe',
    yearsInOffice: '1817–1825',
    portraitUrl: monroe,
    portraitCredit: 'Painted by Samuel F. B. Morse, about 1819',
  },
  {
    number: 6,
    name: 'John Quincy Adams',
    yearsInOffice: '1825–1829',
    portraitUrl: quincyAdams,
    portraitCredit: 'Painted by George P. A. Healy in 1858',
  },
  {
    number: 7,
    name: 'Andrew Jackson',
    yearsInOffice: '1829–1837',
    portraitUrl: jackson,
    portraitCredit: 'Painted by Ralph E. W. Earl',
  },
  {
    number: 8,
    name: 'Martin Van Buren',
    yearsInOffice: '1837–1841',
    portraitUrl: vanBuren,
    portraitCredit: 'Painted by George P. A. Healy in 1858',
  },
  {
    number: 15,
    name: 'James Buchanan',
    yearsInOffice: '1857–1861',
    portraitUrl: buchanan,
    portraitCredit: 'Painted by George P. A. Healy in 1859',
  },
  {
    number: 16,
    name: 'Abraham Lincoln',
    yearsInOffice: '1861–1865',
    portraitUrl: lincoln,
    portraitCredit: 'Painted by George P. A. Healy in 1869',
  },
  {
    number: 25,
    name: 'William McKinley',
    yearsInOffice: '1897–1901',
    portraitUrl: mckinley,
    portraitCredit: 'Painted by Harriet Anderson Stubbs Murphy in 1902',
  },
  {
    number: 26,
    name: 'Theodore Roosevelt',
    yearsInOffice: '1901–1909',
    portraitUrl: roosevelt,
    portraitCredit: 'Painted by John Singer Sargent in 1903',
  },
];

/** The numbers of the presidents on Mount Rushmore, from left to right. */
const mountRushmore: ReadonlyArray<number> = [1, 3, 26, 16];

const presidentWithNumber = (number: number): FakePresident | null =>
  presidents.find((president) => president.number === number) ?? null;

type Route = {
  readonly pattern: RegExp;
  readonly answer: (parameter: number) => FakePresident | null;
};

/**
 * The endpoint's routes. Each answers null when the collection has no such
 * president. A predecessor or a successor is a request for the relationship:
 * the caller does not compute the other president's number.
 */
const routes: ReadonlyArray<Route> = [
  { pattern: /^\/presidents\/(\d+)$/, answer: presidentWithNumber },
  {
    pattern: /^\/presidents\/(\d+)\/predecessor$/,
    answer: (number) => presidentWithNumber(number - 1),
  },
  {
    pattern: /^\/presidents\/(\d+)\/successor$/,
    answer: (number) => presidentWithNumber(number + 1),
  },
  {
    pattern: /^\/mount-rushmore\/(\d+)$/,
    answer: (face) => {
      const number = mountRushmore[face - 1];
      return number == null ? null : presidentWithNumber(number);
    },
  },
];

function respond(url: string): FakePresident | null {
  for (const { pattern, answer } of routes) {
    const match = pattern.exec(url);
    if (match != null) {
      return answer(Number(match[1]));
    }
  }
  throw new Error(`fetchDisposable: no fake response for ${url}`);
}

// Each request takes 300 to 1000 ms.
const randomDelayMs = (): number => 300 + Math.random() * 700;

/**
 * A fake fetch. It starts the request now, and the wrapper resolves with the
 * endpoint's answer after a random delay. The cleanup cancels the request if
 * it has not ended. The wrapper of a cancelled request never settles.
 */
export function fetchDisposable<T>(
  url: string,
): ItemCleanupPair<PromiseWrapper<T>> {
  log('request-start', url);
  let ended = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const promise = new Promise<T>((resolve, reject) => {
    timer = setTimeout(() => {
      ended = true;
      try {
        // As with a real fetch's JSON, the caller states the body's type T.
        const body = respond(url) as T;
        log('request-end', url);
        resolve(body);
      } catch (error) {
        log('request-failed', url);
        reject(error);
      }
    }, randomDelayMs());
  });
  return [
    wrapPromise<T>(promise),
    function cancel() {
      clearTimeout(timer);
      if (!ended) {
        ended = true;
        log('request-cancelled', url);
      }
    },
  ];
}
