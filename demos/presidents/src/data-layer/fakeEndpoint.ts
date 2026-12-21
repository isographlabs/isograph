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
  readonly term: { readonly start: number; readonly end: number };
  readonly portraitUrl: string;
  readonly portraitCredit: string;
};

/** `CREDITS.md` lists the source of each portrait. */
const presidents: ReadonlyArray<FakePresident> = [
  {
    number: 1,
    name: 'George Washington',
    term: { start: 1789, end: 1797 },
    portraitUrl: washington,
    portraitCredit: 'Painted by Gilbert Stuart in 1803',
  },
  {
    number: 2,
    name: 'John Adams',
    term: { start: 1797, end: 1801 },
    portraitUrl: adams,
    portraitCredit: 'Painted by Gilbert Stuart, about 1800 to 1815',
  },
  {
    number: 3,
    name: 'Thomas Jefferson',
    term: { start: 1801, end: 1809 },
    portraitUrl: jefferson,
    portraitCredit: 'Painted by Rembrandt Peale in 1800',
  },
  {
    number: 4,
    name: 'James Madison',
    term: { start: 1809, end: 1817 },
    portraitUrl: madison,
    portraitCredit: 'Painted by John Vanderlyn in 1816',
  },
  {
    number: 5,
    name: 'James Monroe',
    term: { start: 1817, end: 1825 },
    portraitUrl: monroe,
    portraitCredit: 'Painted by Samuel F. B. Morse, about 1819',
  },
  {
    number: 6,
    name: 'John Quincy Adams',
    term: { start: 1825, end: 1829 },
    portraitUrl: quincyAdams,
    portraitCredit: 'Painted by George P. A. Healy in 1858',
  },
  {
    number: 7,
    name: 'Andrew Jackson',
    term: { start: 1829, end: 1837 },
    portraitUrl: jackson,
    portraitCredit: 'Painted by Ralph E. W. Earl',
  },
  {
    number: 8,
    name: 'Martin Van Buren',
    term: { start: 1837, end: 1841 },
    portraitUrl: vanBuren,
    portraitCredit: 'Painted by George P. A. Healy in 1858',
  },
  {
    number: 9,
    name: 'William Henry Harrison',
    term: { start: 1841, end: 1841 },
    portraitUrl: harrison,
    portraitCredit: 'Painted by Albert Gallatin Hoit in 1840',
  },
  {
    number: 10,
    name: 'John Tyler',
    term: { start: 1841, end: 1845 },
    portraitUrl: tyler,
    portraitCredit: 'Painted by George P. A. Healy in 1859',
  },
  {
    number: 11,
    name: 'James K. Polk',
    term: { start: 1845, end: 1849 },
    portraitUrl: polk,
    portraitCredit:
      'Painted by George P. A. Healy in January and February 1846',
  },
  {
    number: 12,
    name: 'Zachary Taylor',
    term: { start: 1849, end: 1850 },
    portraitUrl: taylor,
    portraitCredit: 'Painted by Joseph Henry Bush in 1848',
  },
  {
    number: 13,
    name: 'Millard Fillmore',
    term: { start: 1850, end: 1853 },
    portraitUrl: fillmore,
    portraitCredit: 'Painted by George P. A. Healy in 1857',
  },
  {
    number: 14,
    name: 'Franklin Pierce',
    term: { start: 1853, end: 1857 },
    portraitUrl: pierce,
    portraitCredit: 'Painted by George P. A. Healy in 1858',
  },
  {
    number: 15,
    name: 'James Buchanan',
    term: { start: 1857, end: 1861 },
    portraitUrl: buchanan,
    portraitCredit: 'Painted by George P. A. Healy in 1859',
  },
  {
    number: 16,
    name: 'Abraham Lincoln',
    term: { start: 1861, end: 1865 },
    portraitUrl: lincoln,
    portraitCredit: 'Painted by George P. A. Healy in 1869',
  },
  {
    number: 17,
    name: 'Andrew Johnson',
    term: { start: 1865, end: 1869 },
    portraitUrl: johnson,
    portraitCredit: 'Painted by Washington Bogart Cooper, after 1866',
  },
  {
    number: 18,
    name: 'Ulysses S. Grant',
    term: { start: 1869, end: 1877 },
    portraitUrl: grant,
    portraitCredit: 'Painted by Thomas Le Clear, between 1875 and 1885',
  },
  {
    number: 19,
    name: 'Rutherford B. Hayes',
    term: { start: 1877, end: 1881 },
    portraitUrl: hayes,
    portraitCredit: 'Painted by Daniel Huntington in 1884',
  },
  {
    number: 20,
    name: 'James A. Garfield',
    term: { start: 1881, end: 1881 },
    portraitUrl: garfield,
    portraitCredit: 'Painted by Calvin Curtis in 1881',
  },
  {
    number: 21,
    name: 'Chester A. Arthur',
    term: { start: 1881, end: 1885 },
    portraitUrl: arthur,
    portraitCredit: 'Painted by Daniel Huntington in 1885',
  },
  {
    number: 22,
    name: 'Grover Cleveland',
    term: { start: 1885, end: 1889 },
    portraitUrl: cleveland,
    portraitCredit: 'Painted by Eastman Johnson in 1884',
  },
  {
    number: 23,
    name: 'Benjamin Harrison',
    term: { start: 1889, end: 1893 },
    portraitUrl: benjaminHarrison,
    portraitCredit: 'Painted by Eastman Johnson in 1895',
  },
  {
    number: 24,
    name: 'Grover Cleveland',
    term: { start: 1893, end: 1897 },
    portraitUrl: cleveland,
    portraitCredit: 'Painted by Eastman Johnson in 1884',
  },
  {
    number: 25,
    name: 'William McKinley',
    term: { start: 1897, end: 1901 },
    portraitUrl: mckinley,
    portraitCredit: 'Painted by Harriet Anderson Stubbs Murphy in 1902',
  },
  {
    number: 26,
    name: 'Theodore Roosevelt',
    term: { start: 1901, end: 1909 },
    portraitUrl: roosevelt,
    portraitCredit: 'Painted by John Singer Sargent in 1903',
  },
  {
    number: 27,
    name: 'William Howard Taft',
    term: { start: 1909, end: 1913 },
    portraitUrl: taft,
    portraitCredit: 'Painted by Anders Zorn in 1911',
  },
  {
    number: 28,
    name: 'Woodrow Wilson',
    term: { start: 1913, end: 1921 },
    portraitUrl: wilson,
    portraitCredit: 'Painted by Frank Graham Cootes in 1913',
  },
  {
    number: 29,
    name: 'Warren G. Harding',
    term: { start: 1921, end: 1923 },
    portraitUrl: harding,
    portraitCredit: 'Painted by Edmund Hodgson Smart in June 1922',
  },
  {
    number: 30,
    name: 'Calvin Coolidge',
    term: { start: 1923, end: 1929 },
    portraitUrl: coolidge,
    portraitCredit: 'Painted by Philip de László in 1926',
  },
  {
    number: 31,
    name: 'Herbert Hoover',
    term: { start: 1929, end: 1933 },
    portraitUrl: hoover,
    portraitCredit: 'Painted by Edmund Charles Tarbell in 1921',
  },
  {
    number: 32,
    name: 'Franklin D. Roosevelt',
    term: { start: 1933, end: 1945 },
    portraitUrl: franklinRoosevelt,
    portraitCredit: 'Painted by Douglas Chandor in 1945',
  },
  {
    number: 33,
    name: 'Harry S. Truman',
    term: { start: 1945, end: 1953 },
    portraitUrl: truman,
    portraitCredit: 'Painted by Greta Kempton in 1947',
  },
  {
    number: 34,
    name: 'Dwight D. Eisenhower',
    term: { start: 1953, end: 1961 },
    portraitUrl: eisenhower,
    portraitCredit: 'Painted by Thomas Edgar Stephens in 1947',
  },
  {
    number: 35,
    name: 'John F. Kennedy',
    term: { start: 1961, end: 1963 },
    portraitUrl: kennedy,
    portraitCredit: 'Painted by Aaron Shikler in 1970',
  },
  {
    number: 36,
    name: 'Lyndon B. Johnson',
    term: { start: 1963, end: 1969 },
    portraitUrl: lyndonJohnson,
    portraitCredit: 'Painted by Elizabeth Shoumatoff in 1968',
  },
  {
    number: 37,
    name: 'Richard Nixon',
    term: { start: 1969, end: 1974 },
    portraitUrl: nixon,
    portraitCredit: 'Painted by James Anthony Wills in 1984',
  },
];

const presidentWithNumber = (number: number): FakePresident | null =>
  presidents.find((president) => president.number === number) ?? null;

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

function respond(url: string): FakePresident | null {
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
export function fetchDisposable(
  url: string,
): ItemCleanupPair<PromiseWrapper<FakePresident | null>> {
  log('request-start', url);
  let ended = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const promise = new Promise<FakePresident | null>((resolve, reject) => {
    timer = setTimeout(() => {
      ended = true;
      try {
        const body = respond(url);
        log('request-end', url);
        resolve(body);
      } catch (error) {
        log('request-failed', url);
        reject(error);
      }
    }, randomDelayMs());
  });
  return [
    wrapPromise(promise),
    function cancel() {
      clearTimeout(timer);
      if (!ended) {
        ended = true;
        log('request-cancelled', url);
      }
    },
  ];
}
