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
import harrison from './portraits/09-harrison.webp';
import tyler from './portraits/10-tyler.webp';
import polk from './portraits/11-polk.webp';
import taylor from './portraits/12-taylor.webp';
import fillmore from './portraits/13-fillmore.webp';
import pierce from './portraits/14-pierce.webp';
import buchanan from './portraits/15-buchanan.webp';
import lincoln from './portraits/16-lincoln.webp';
import johnson from './portraits/17-johnson.webp';
import grant from './portraits/18-grant.webp';
import hayes from './portraits/19-hayes.webp';
import garfield from './portraits/20-garfield.webp';
import arthur from './portraits/21-arthur.webp';
import cleveland from './portraits/22-cleveland.webp';
import benjaminHarrison from './portraits/23-benjamin-harrison.webp';
import mckinley from './portraits/25-mckinley.webp';
import roosevelt from './portraits/26-roosevelt.webp';
import taft from './portraits/27-taft.webp';
import wilson from './portraits/28-wilson.webp';
import harding from './portraits/29-harding.webp';
import coolidge from './portraits/30-coolidge.webp';
import hoover from './portraits/31-hoover.webp';
import franklinRoosevelt from './portraits/32-franklin-roosevelt.webp';
import truman from './portraits/33-truman.webp';
import eisenhower from './portraits/34-eisenhower.webp';
import kennedy from './portraits/35-kennedy.webp';
import lyndonJohnson from './portraits/36-lyndon-johnson.webp';
import nixon from './portraits/37-nixon.webp';

type FakePresident = {
  readonly number: number;
  readonly name: string;
  readonly yearsInOffice: string;
  readonly portraitUrl: string;
  readonly portraitCredit: string;
};

/** `CREDITS.md` lists the source of each portrait. */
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
    number: 9,
    name: 'William Henry Harrison',
    yearsInOffice: '1841',
    portraitUrl: harrison,
    portraitCredit: 'Painted by Albert Gallatin Hoit in 1840',
  },
  {
    number: 10,
    name: 'John Tyler',
    yearsInOffice: '1841–1845',
    portraitUrl: tyler,
    portraitCredit: 'Painted by George P. A. Healy in 1859',
  },
  {
    number: 11,
    name: 'James K. Polk',
    yearsInOffice: '1845–1849',
    portraitUrl: polk,
    portraitCredit:
      'Painted by George P. A. Healy in January and February 1846',
  },
  {
    number: 12,
    name: 'Zachary Taylor',
    yearsInOffice: '1849–1850',
    portraitUrl: taylor,
    portraitCredit: 'Painted by Joseph Henry Bush in 1848',
  },
  {
    number: 13,
    name: 'Millard Fillmore',
    yearsInOffice: '1850–1853',
    portraitUrl: fillmore,
    portraitCredit: 'Painted by George P. A. Healy in 1857',
  },
  {
    number: 14,
    name: 'Franklin Pierce',
    yearsInOffice: '1853–1857',
    portraitUrl: pierce,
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
    number: 17,
    name: 'Andrew Johnson',
    yearsInOffice: '1865–1869',
    portraitUrl: johnson,
    portraitCredit: 'Painted by Washington Bogart Cooper, after 1866',
  },
  {
    number: 18,
    name: 'Ulysses S. Grant',
    yearsInOffice: '1869–1877',
    portraitUrl: grant,
    portraitCredit: 'Painted by Thomas Le Clear, between 1875 and 1885',
  },
  {
    number: 19,
    name: 'Rutherford B. Hayes',
    yearsInOffice: '1877–1881',
    portraitUrl: hayes,
    portraitCredit: 'Painted by Daniel Huntington in 1884',
  },
  {
    number: 20,
    name: 'James A. Garfield',
    yearsInOffice: '1881',
    portraitUrl: garfield,
    portraitCredit: 'Painted by Calvin Curtis in 1881',
  },
  {
    number: 21,
    name: 'Chester A. Arthur',
    yearsInOffice: '1881–1885',
    portraitUrl: arthur,
    portraitCredit: 'Painted by Daniel Huntington in 1885',
  },
  {
    number: 22,
    name: 'Grover Cleveland',
    yearsInOffice: '1885–1889',
    portraitUrl: cleveland,
    portraitCredit: 'Painted by Eastman Johnson in 1884',
  },
  {
    number: 23,
    name: 'Benjamin Harrison',
    yearsInOffice: '1889–1893',
    portraitUrl: benjaminHarrison,
    portraitCredit: 'Painted by Eastman Johnson in 1895',
  },
  {
    number: 24,
    name: 'Grover Cleveland',
    yearsInOffice: '1893–1897',
    portraitUrl: cleveland,
    portraitCredit: 'Painted by Eastman Johnson in 1884',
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
  {
    number: 27,
    name: 'William Howard Taft',
    yearsInOffice: '1909–1913',
    portraitUrl: taft,
    portraitCredit: 'Painted by Anders Zorn in 1911',
  },
  {
    number: 28,
    name: 'Woodrow Wilson',
    yearsInOffice: '1913–1921',
    portraitUrl: wilson,
    portraitCredit: 'Painted by Frank Graham Cootes in 1913',
  },
  {
    number: 29,
    name: 'Warren G. Harding',
    yearsInOffice: '1921–1923',
    portraitUrl: harding,
    portraitCredit: 'Painted by Edmund Hodgson Smart in June 1922',
  },
  {
    number: 30,
    name: 'Calvin Coolidge',
    yearsInOffice: '1923–1929',
    portraitUrl: coolidge,
    portraitCredit: 'Painted by Philip de László in 1926',
  },
  {
    number: 31,
    name: 'Herbert Hoover',
    yearsInOffice: '1929–1933',
    portraitUrl: hoover,
    portraitCredit: 'Painted by Edmund Charles Tarbell in 1921',
  },
  {
    number: 32,
    name: 'Franklin D. Roosevelt',
    yearsInOffice: '1933–1945',
    portraitUrl: franklinRoosevelt,
    portraitCredit: 'Painted by Douglas Chandor in 1945',
  },
  {
    number: 33,
    name: 'Harry S. Truman',
    yearsInOffice: '1945–1953',
    portraitUrl: truman,
    portraitCredit: 'Painted by Greta Kempton in 1947',
  },
  {
    number: 34,
    name: 'Dwight D. Eisenhower',
    yearsInOffice: '1953–1961',
    portraitUrl: eisenhower,
    portraitCredit: 'Painted by Thomas Edgar Stephens in 1947',
  },
  {
    number: 35,
    name: 'John F. Kennedy',
    yearsInOffice: '1961–1963',
    portraitUrl: kennedy,
    portraitCredit: 'Painted by Aaron Shikler in 1970',
  },
  {
    number: 36,
    name: 'Lyndon B. Johnson',
    yearsInOffice: '1963–1969',
    portraitUrl: lyndonJohnson,
    portraitCredit: 'Painted by Elizabeth Shoumatoff in 1968',
  },
  {
    number: 37,
    name: 'Richard Nixon',
    yearsInOffice: '1969–1974',
    portraitUrl: nixon,
    portraitCredit: 'Painted by James Anthony Wills in 1984',
  },
];

const presidentWithNumber = (number: number): FakePresident | null =>
  presidents.find((president) => president.number === number) ?? null;

declare const cursorBrand: unique symbol;

/**
 * A position in the list of presidents. Only this endpoint mints a cursor,
 * and what the string holds is its own encoding.
 */
export type Cursor = string & { readonly [cursorBrand]: true };

type PresidentPage = {
  readonly items: ReadonlyArray<FakePresident>;
  readonly pageInfo: {
    readonly endCursor: Cursor;
    readonly hasNextPage: boolean;
  };
};

// A cursor holds the number of the last president on its page. The cursor
// of the start of the list holds 0.
const cursorAfter = (number: number): Cursor => String(number) as Cursor;

// One page request in ten fails, so that the demo shows a failed page and
// its retry.
function pageAfter(after: number, first: number): PresidentPage {
  if (Math.random() < 0.1) {
    throw new Error('The page request failed.');
  }
  const following = presidents.filter((president) => president.number > after);
  const items = following.slice(0, first);
  return {
    items,
    pageInfo: {
      endCursor: cursorAfter(items.at(-1)?.number ?? after),
      hasNextPage: following.length > items.length,
    },
  };
}

type Route = {
  readonly pattern: RegExp;
  readonly answer: (parameter: number) => FakePresident | null;
};

// A predecessor or a successor is a request for the relationship: the caller
// does not compute the other president's number.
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
];

const pagePattern = /^\/presidents\?(?:after=(\d+)&)?first=(\d+)$/;

function respond(url: string): FakePresident | PresidentPage | null {
  const page = pagePattern.exec(url);
  if (page != null) {
    return pageAfter(Number(page[1] ?? 0), Number(page[2]));
  }
  for (const { pattern, answer } of routes) {
    const match = pattern.exec(url);
    if (match != null) {
      return answer(Number(match[1]));
    }
  }
  throw new Error(`fetchDisposable: no fake response for ${url}`);
}

const randomDelayMs = (): number => 300 + Math.random() * 700;

/** The wrapper of a cancelled request never settles. */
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
