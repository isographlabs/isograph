import type { ItemCleanupPair } from '@isograph/disposable-types';
import { brand, type PromiseWrapper, wrapPromise } from '@isograph/runtime';
import type {
  Assassination,
  Death,
  DeathReason,
  Medical,
  Name,
  PresidentId,
  Resignation,
  TermEnd,
} from '../__isograph/types';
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

export type FakePresident = {
  readonly number: number;
  // These IDs preserve the original storage keys even if a name changes.
  readonly id: PresidentId;
  readonly name: string;
  readonly term: {
    readonly start: number;
    readonly end: number;
    readonly outcome: TermEnd;
  };
  readonly portraitUrl: string;
  readonly portraitCredit: string;
};

const completed: TermEnd = { kind: 'TermEnd.Completed', value: null };

function assassination(assassin: string): DeathReason {
  return {
    kind: 'DeathReason.Assassination',
    value: brand<Assassination>({ assassin: brand<Name>(assassin) }),
  };
}

function medical(reason: string): DeathReason {
  return {
    kind: 'DeathReason.Medical',
    value: brand<Medical>({ reason }),
  };
}

function diedInOffice(
  date: string,
  successorName: string,
  reason: DeathReason,
): TermEnd {
  return {
    kind: 'TermEnd.DiedInOffice',
    value: brand<Death>({
      date,
      successorName: brand<Name>(successorName),
      reason,
    }),
  };
}

const nixonResignation: TermEnd = {
  kind: 'TermEnd.Resigned',
  value: brand<Resignation>({
    effectiveDate: 'August 9, 1974',
    letterUrl:
      'https://www.archives.gov/files/historical-docs/doc-content/images/nixon-resignation-letter.pdf',
  }),
};

const groverCleveland = {
  id: brand<PresidentId>('Grover Cleveland'),
  name: 'Grover Cleveland',
  portraitUrl: cleveland,
  portraitCredit: 'Painted by Eastman Johnson in 1884',
};

/** `CREDITS.md` lists the source of each portrait. */
const presidents: ReadonlyArray<FakePresident> = [
  {
    number: 1,
    id: brand<PresidentId>('George Washington'),
    name: 'George Washington',
    term: { start: 1789, end: 1797, outcome: completed },
    portraitUrl: washington,
    portraitCredit: 'Painted by Gilbert Stuart in 1803',
  },
  {
    number: 2,
    id: brand<PresidentId>('John Adams'),
    name: 'John Adams',
    term: { start: 1797, end: 1801, outcome: completed },
    portraitUrl: adams,
    portraitCredit: 'Painted by Gilbert Stuart, about 1800 to 1815',
  },
  {
    number: 3,
    id: brand<PresidentId>('Thomas Jefferson'),
    name: 'Thomas Jefferson',
    term: { start: 1801, end: 1809, outcome: completed },
    portraitUrl: jefferson,
    portraitCredit: 'Painted by Rembrandt Peale in 1800',
  },
  {
    number: 4,
    id: brand<PresidentId>('James Madison'),
    name: 'James Madison',
    term: { start: 1809, end: 1817, outcome: completed },
    portraitUrl: madison,
    portraitCredit: 'Painted by John Vanderlyn in 1816',
  },
  {
    number: 5,
    id: brand<PresidentId>('James Monroe'),
    name: 'James Monroe',
    term: { start: 1817, end: 1825, outcome: completed },
    portraitUrl: monroe,
    portraitCredit: 'Painted by Samuel F. B. Morse, about 1819',
  },
  {
    number: 6,
    id: brand<PresidentId>('John Quincy Adams'),
    name: 'John Quincy Adams',
    term: { start: 1825, end: 1829, outcome: completed },
    portraitUrl: quincyAdams,
    portraitCredit: 'Painted by George P. A. Healy in 1858',
  },
  {
    number: 7,
    id: brand<PresidentId>('Andrew Jackson'),
    name: 'Andrew Jackson',
    term: { start: 1829, end: 1837, outcome: completed },
    portraitUrl: jackson,
    portraitCredit: 'Painted by Ralph E. W. Earl',
  },
  {
    number: 8,
    id: brand<PresidentId>('Martin Van Buren'),
    name: 'Martin Van Buren',
    term: { start: 1837, end: 1841, outcome: completed },
    portraitUrl: vanBuren,
    portraitCredit: 'Painted by George P. A. Healy in 1858',
  },
  {
    number: 9,
    id: brand<PresidentId>('William Henry Harrison'),
    name: 'William Henry Harrison',
    term: {
      start: 1841,
      end: 1841,
      outcome: diedInOffice(
        'April 4, 1841',
        'John Tyler',
        medical('His doctors diagnosed pneumonia'),
      ),
    },
    portraitUrl: harrison,
    portraitCredit: 'Painted by Albert Gallatin Hoit in 1840',
  },
  {
    number: 10,
    id: brand<PresidentId>('John Tyler'),
    name: 'John Tyler',
    term: { start: 1841, end: 1845, outcome: completed },
    portraitUrl: tyler,
    portraitCredit: 'Painted by George P. A. Healy in 1859',
  },
  {
    number: 11,
    id: brand<PresidentId>('James K. Polk'),
    name: 'James K. Polk',
    term: { start: 1845, end: 1849, outcome: completed },
    portraitUrl: polk,
    portraitCredit:
      'Painted by George P. A. Healy in January and February 1846',
  },
  {
    number: 12,
    id: brand<PresidentId>('Zachary Taylor'),
    name: 'Zachary Taylor',
    term: {
      start: 1849,
      end: 1850,
      outcome: diedInOffice(
        'July 9, 1850',
        'Millard Fillmore',
        medical('His doctors diagnosed acute gastroenteritis'),
      ),
    },
    portraitUrl: taylor,
    portraitCredit: 'Painted by Joseph Henry Bush in 1848',
  },
  {
    number: 13,
    id: brand<PresidentId>('Millard Fillmore'),
    name: 'Millard Fillmore',
    term: { start: 1850, end: 1853, outcome: completed },
    portraitUrl: fillmore,
    portraitCredit: 'Painted by George P. A. Healy in 1857',
  },
  {
    number: 14,
    id: brand<PresidentId>('Franklin Pierce'),
    name: 'Franklin Pierce',
    term: { start: 1853, end: 1857, outcome: completed },
    portraitUrl: pierce,
    portraitCredit: 'Painted by George P. A. Healy in 1858',
  },
  {
    number: 15,
    id: brand<PresidentId>('James Buchanan'),
    name: 'James Buchanan',
    term: { start: 1857, end: 1861, outcome: completed },
    portraitUrl: buchanan,
    portraitCredit: 'Painted by George P. A. Healy in 1859',
  },
  {
    number: 16,
    id: brand<PresidentId>('Abraham Lincoln'),
    name: 'Abraham Lincoln',
    term: {
      start: 1861,
      end: 1865,
      outcome: diedInOffice(
        'April 15, 1865',
        'Andrew Johnson',
        assassination('John Wilkes Booth'),
      ),
    },
    portraitUrl: lincoln,
    portraitCredit: 'Painted by George P. A. Healy in 1869',
  },
  {
    number: 17,
    id: brand<PresidentId>('Andrew Johnson'),
    name: 'Andrew Johnson',
    term: { start: 1865, end: 1869, outcome: completed },
    portraitUrl: johnson,
    portraitCredit: 'Painted by Washington Bogart Cooper, after 1866',
  },
  {
    number: 18,
    id: brand<PresidentId>('Ulysses S. Grant'),
    name: 'Ulysses S. Grant',
    term: { start: 1869, end: 1877, outcome: completed },
    portraitUrl: grant,
    portraitCredit: 'Painted by Thomas Le Clear, between 1875 and 1885',
  },
  {
    number: 19,
    id: brand<PresidentId>('Rutherford B. Hayes'),
    name: 'Rutherford B. Hayes',
    term: { start: 1877, end: 1881, outcome: completed },
    portraitUrl: hayes,
    portraitCredit: 'Painted by Daniel Huntington in 1884',
  },
  {
    number: 20,
    id: brand<PresidentId>('James A. Garfield'),
    name: 'James A. Garfield',
    term: {
      start: 1881,
      end: 1881,
      outcome: diedInOffice(
        'September 19, 1881',
        'Chester A. Arthur',
        assassination('Charles Guiteau'),
      ),
    },
    portraitUrl: garfield,
    portraitCredit: 'Painted by Calvin Curtis in 1881',
  },
  {
    number: 21,
    id: brand<PresidentId>('Chester A. Arthur'),
    name: 'Chester A. Arthur',
    term: { start: 1881, end: 1885, outcome: completed },
    portraitUrl: arthur,
    portraitCredit: 'Painted by Daniel Huntington in 1885',
  },
  {
    number: 22,
    ...groverCleveland,
    term: { start: 1885, end: 1889, outcome: completed },
  },
  {
    number: 23,
    id: brand<PresidentId>('Benjamin Harrison'),
    name: 'Benjamin Harrison',
    term: { start: 1889, end: 1893, outcome: completed },
    portraitUrl: benjaminHarrison,
    portraitCredit: 'Painted by Eastman Johnson in 1895',
  },
  {
    number: 24,
    ...groverCleveland,
    term: { start: 1893, end: 1897, outcome: completed },
  },
  {
    number: 25,
    id: brand<PresidentId>('William McKinley'),
    name: 'William McKinley',
    term: {
      start: 1897,
      end: 1901,
      outcome: diedInOffice(
        'September 14, 1901',
        'Theodore Roosevelt',
        assassination('Leon Czolgosz'),
      ),
    },
    portraitUrl: mckinley,
    portraitCredit: 'Painted by Harriet Anderson Stubbs Murphy in 1902',
  },
  {
    number: 26,
    id: brand<PresidentId>('Theodore Roosevelt'),
    name: 'Theodore Roosevelt',
    term: { start: 1901, end: 1909, outcome: completed },
    portraitUrl: roosevelt,
    portraitCredit: 'Painted by John Singer Sargent in 1903',
  },
  {
    number: 27,
    id: brand<PresidentId>('William Howard Taft'),
    name: 'William Howard Taft',
    term: { start: 1909, end: 1913, outcome: completed },
    portraitUrl: taft,
    portraitCredit: 'Painted by Anders Zorn in 1911',
  },
  {
    number: 28,
    id: brand<PresidentId>('Woodrow Wilson'),
    name: 'Woodrow Wilson',
    term: { start: 1913, end: 1921, outcome: completed },
    portraitUrl: wilson,
    portraitCredit: 'Painted by Frank Graham Cootes in 1913',
  },
  {
    number: 29,
    id: brand<PresidentId>('Warren G. Harding'),
    name: 'Warren G. Harding',
    term: {
      start: 1921,
      end: 1923,
      outcome: diedInOffice(
        'August 2, 1923',
        'Calvin Coolidge',
        medical('Likely a heart attack'),
      ),
    },
    portraitUrl: harding,
    portraitCredit: 'Painted by Edmund Hodgson Smart in June 1922',
  },
  {
    number: 30,
    id: brand<PresidentId>('Calvin Coolidge'),
    name: 'Calvin Coolidge',
    term: { start: 1923, end: 1929, outcome: completed },
    portraitUrl: coolidge,
    portraitCredit: 'Painted by Philip de László in 1926',
  },
  {
    number: 31,
    id: brand<PresidentId>('Herbert Hoover'),
    name: 'Herbert Hoover',
    term: { start: 1929, end: 1933, outcome: completed },
    portraitUrl: hoover,
    portraitCredit: 'Painted by Edmund Charles Tarbell in 1921',
  },
  {
    number: 32,
    id: brand<PresidentId>('Franklin D. Roosevelt'),
    name: 'Franklin D. Roosevelt',
    term: {
      start: 1933,
      end: 1945,
      outcome: diedInOffice(
        'April 12, 1945',
        'Harry S. Truman',
        medical('Cerebral hemorrhage'),
      ),
    },
    portraitUrl: franklinRoosevelt,
    portraitCredit: 'Painted by Douglas Chandor in 1945',
  },
  {
    number: 33,
    id: brand<PresidentId>('Harry S. Truman'),
    name: 'Harry S. Truman',
    term: { start: 1945, end: 1953, outcome: completed },
    portraitUrl: truman,
    portraitCredit: 'Painted by Greta Kempton in 1947',
  },
  {
    number: 34,
    id: brand<PresidentId>('Dwight D. Eisenhower'),
    name: 'Dwight D. Eisenhower',
    term: { start: 1953, end: 1961, outcome: completed },
    portraitUrl: eisenhower,
    portraitCredit: 'Painted by Thomas Edgar Stephens in 1947',
  },
  {
    number: 35,
    id: brand<PresidentId>('John F. Kennedy'),
    name: 'John F. Kennedy',
    term: {
      start: 1961,
      end: 1963,
      outcome: diedInOffice(
        'November 22, 1963',
        'Lyndon B. Johnson',
        assassination('Lee Harvey Oswald'),
      ),
    },
    portraitUrl: kennedy,
    portraitCredit: 'Painted by Aaron Shikler in 1970',
  },
  {
    number: 36,
    id: brand<PresidentId>('Lyndon B. Johnson'),
    name: 'Lyndon B. Johnson',
    term: { start: 1963, end: 1969, outcome: completed },
    portraitUrl: lyndonJohnson,
    portraitCredit: 'Painted by Elizabeth Shoumatoff in 1968',
  },
  {
    number: 37,
    id: brand<PresidentId>('Richard Nixon'),
    name: 'Richard Nixon',
    term: { start: 1969, end: 1974, outcome: nixonResignation },
    portraitUrl: nixon,
    portraitCredit: 'Painted by James Anthony Wills in 1984',
  },
];

const presidentWithNumber = (termNumber: number): FakePresident | null =>
  presidents.find((president) => president.number === termNumber) ?? null;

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
    answer: (termNumber) => presidentWithNumber(termNumber - 1),
  },
  {
    pattern: /^\/presidents\/(\d+)\/successor$/,
    answer: (termNumber) => presidentWithNumber(termNumber + 1),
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

const randomDelayMs = (): number => Math.random() * 1300;

export function fetchDisposable(url: string) {
  return request(url, () => respond(url));
}

export function fetchPresidents(ids: ReadonlyArray<PresidentId>) {
  const query = new URLSearchParams();
  ids.forEach((id) => query.append('id', id));
  return request(`/presidents?${query}`, () => {
    const remaining = new Set(ids);
    return presidents.filter(({ id }) => remaining.delete(id));
  });
}

export function fetchFunFact(id: PresidentId) {
  const url = `/fun-fact?${new URLSearchParams({ id })}`;
  return request(url, () => {
    // One request in ten fails so that the demo shows "Try again".
    if (Math.random() < 0.1) throw new Error('The fun fact request failed.');
    const funFact = funFacts.get(id);
    if (funFact == null) throw new Error(`No fun fact for ${id}.`);
    return funFact;
  });
}

export function fetchBirthplace(id: PresidentId) {
  const url = `/birthplace?${new URLSearchParams({ id })}`;
  return request(url, () => {
    const birthplace = birthplaces.get(id);
    if (birthplace == null) throw new Error(`No birthplace for ${id}.`);
    return birthplace;
  });
}

export function fetchFacts(id: PresidentId) {
  const url = `/facts?${new URLSearchParams({ id })}`;
  return request(url, () => {
    // One request in ten fails so that the demo shows "Try again".
    if (Math.random() < 0.1) throw new Error('The facts request failed.');
    const birthplace = birthplaces.get(id);
    const funFact = funFacts.get(id);
    if (birthplace == null || funFact == null) {
      throw new Error(`No facts for ${id}.`);
    }
    return { birthplace, funFact };
  });
}

const birthplaces: ReadonlyMap<string, string> = new Map([
  ['George Washington', 'Westmoreland County, Virginia'],
  ['John Adams', 'Braintree, Massachusetts'],
  ['Thomas Jefferson', 'Shadwell, Virginia'],
  ['James Madison', 'Port Conway, Virginia'],
  ['James Monroe', 'Westmoreland County, Virginia'],
  ['John Quincy Adams', 'Braintree, Massachusetts'],
  ['Andrew Jackson', 'the Waxhaws, on the border of the Carolinas'],
  ['Martin Van Buren', 'Kinderhook, New York'],
  ['William Henry Harrison', 'Charles City County, Virginia'],
  ['John Tyler', 'Charles City County, Virginia'],
  ['James K. Polk', 'Pineville, North Carolina'],
  ['Zachary Taylor', 'Orange County, Virginia'],
  ['Millard Fillmore', 'Cayuga County, New York'],
  ['Franklin Pierce', 'Hillsborough, New Hampshire'],
  ['James Buchanan', 'Cove Gap, Pennsylvania'],
  ['Abraham Lincoln', 'Hodgenville, Kentucky'],
  ['Andrew Johnson', 'Raleigh, North Carolina'],
  ['Ulysses S. Grant', 'Point Pleasant, Ohio'],
  ['Rutherford B. Hayes', 'Delaware, Ohio'],
  ['James A. Garfield', 'Moreland Hills, Ohio'],
  ['Chester A. Arthur', 'Fairfield, Vermont'],
  ['Grover Cleveland', 'Caldwell, New Jersey'],
  ['Benjamin Harrison', 'North Bend, Ohio'],
  ['William McKinley', 'Niles, Ohio'],
  ['Theodore Roosevelt', 'New York City'],
  ['William Howard Taft', 'Cincinnati, Ohio'],
  ['Woodrow Wilson', 'Staunton, Virginia'],
  ['Warren G. Harding', 'Blooming Grove, Ohio'],
  ['Calvin Coolidge', 'Plymouth Notch, Vermont'],
  ['Herbert Hoover', 'West Branch, Iowa'],
  ['Franklin D. Roosevelt', 'Hyde Park, New York'],
  ['Harry S. Truman', 'Lamar, Missouri'],
  ['Dwight D. Eisenhower', 'Denison, Texas'],
  ['John F. Kennedy', 'Brookline, Massachusetts'],
  ['Lyndon B. Johnson', 'Stonewall, Texas'],
  ['Richard Nixon', 'Yorba Linda, California'],
]);

const funFacts: ReadonlyMap<string, string> = new Map([
  [
    'George Washington',
    'George Washington is the only president whom the electors chose unanimously.',
  ],
  [
    'John Adams',
    'John Adams was the first president to live in the White House.',
  ],
  [
    'Thomas Jefferson',
    'Thomas Jefferson wrote his own epitaph, and it does not mention that he was president.',
  ],
  [
    'James Madison',
    'James Madison, at five feet four inches, was the shortest president.',
  ],
  [
    'James Monroe',
    'James Monroe was the third president to die on Independence Day.',
  ],
  [
    'John Quincy Adams',
    'John Quincy Adams was the first president whose father had also been president.',
  ],
  [
    'Andrew Jackson',
    'Andrew Jackson killed Charles Dickinson in a duel in 1806.',
  ],
  [
    'Martin Van Buren',
    'Martin Van Buren is the only president whose first language was not English. He grew up speaking Dutch.',
  ],
  [
    'William Henry Harrison',
    'William Henry Harrison died after 31 days in office, the shortest presidency.',
  ],
  ['John Tyler', 'John Tyler had 15 children, more than any other president.'],
  [
    'James K. Polk',
    'James K. Polk promised to serve only one term, and he kept the promise.',
  ],
  [
    'Zachary Taylor',
    'Zachary Taylor had never voted before 1848, the year he was elected president.',
  ],
  [
    'Millard Fillmore',
    'Millard Fillmore was the last president who belonged to the Whig Party while in office.',
  ],
  [
    'Franklin Pierce',
    'Franklin Pierce was the first president to deliver his inaugural address from memory.',
  ],
  ['James Buchanan', 'James Buchanan is the only president who never married.'],
  [
    'Abraham Lincoln',
    'Abraham Lincoln is the only president who held a patent. It covered a device that floats riverboats over shallow water.',
  ],
  [
    'Andrew Johnson',
    'Andrew Johnson worked as a tailor before he entered politics.',
  ],
  ['Ulysses S. Grant', 'Ulysses S. Grant was born Hiram Ulysses Grant.'],
  [
    'Rutherford B. Hayes',
    'Rutherford B. Hayes was the first president to take the oath of office in the White House.',
  ],
  [
    'James A. Garfield',
    'James A. Garfield published his own proof of the Pythagorean theorem in 1876.',
  ],
  [
    'Chester A. Arthur',
    'Chester A. Arthur had the White House remodeled, with a fifty-foot glass screen by Louis Comfort Tiffany.',
  ],
  [
    'Grover Cleveland',
    'Grover Cleveland married in the Blue Room of the White House in 1886, during his first term.',
  ],
  [
    'Benjamin Harrison',
    'Benjamin Harrison brought electricity to the White House, but he and his wife feared the light switches.',
  ],
  [
    'William McKinley',
    'William McKinley campaigned in 1896 from his front porch in Canton, Ohio.',
  ],
  [
    'Theodore Roosevelt',
    'Theodore Roosevelt won the 1906 Nobel Peace Prize for helping to end the Russo-Japanese War.',
  ],
  [
    'William Howard Taft',
    'William Howard Taft is the only person to have been both president and chief justice.',
  ],
  ['Woodrow Wilson', 'Woodrow Wilson is the only president who earned a PhD.'],
  [
    'Warren G. Harding',
    'Warren G. Harding was the first sitting senator elected president.',
  ],
  [
    'Calvin Coolidge',
    'Calvin Coolidge is the only president born on Independence Day.',
  ],
  [
    'Herbert Hoover',
    'Herbert Hoover developed gold mines in China before he entered politics.',
  ],
  [
    'Franklin D. Roosevelt',
    'Franklin D. Roosevelt is the only president who served more than two terms.',
  ],
  [
    'Harry S. Truman',
    'The S in Harry S. Truman does not stand for any one name.',
  ],
  [
    'Dwight D. Eisenhower',
    'Dwight D. Eisenhower had golf balls painted black so that he could see them against snow.',
  ],
  [
    'John F. Kennedy',
    'John F. Kennedy, at 43, was the youngest person elected president.',
  ],
  [
    'Lyndon B. Johnson',
    'Lyndon B. Johnson took the oath of office aboard Air Force One.',
  ],
  ['Richard Nixon', 'Richard Nixon was the first president to visit Israel.'],
]);

type FakeEdge = { readonly cursor: string; readonly node: FakePresident };

export type FakeConnection = {
  readonly edges: ReadonlyArray<FakeEdge>;
  readonly pageInfo: {
    readonly hasNextPage: boolean;
    readonly hasPreviousPage: boolean;
    readonly startCursor: string | null;
    readonly endCursor: string | null;
  };
};

const cursorOf = ({ number }: FakePresident): string => btoa(`term:${number}`);

/**
 * `first` and `after` are those of
 * https://relay.dev/graphql/connections.htm.
 */
export function fetchConnection(first: number, after: string | null) {
  const query = new URLSearchParams({
    ...(after == null ? {} : { after }),
    first: String(first),
  });
  return request(`/presidents?${query}`, (): FakeConnection => {
    // One later page in ten fails so that the demo shows Retry.
    if (after != null && Math.random() < 0.1) {
      throw new Error('The page request failed.');
    }
    const start =
      presidents.findIndex((president) => cursorOf(president) === after) + 1;
    const edges = presidents
      .slice(start, start + first)
      .map((node) => ({ cursor: cursorOf(node), node }));
    return {
      edges,
      pageInfo: {
        hasNextPage: start + first < presidents.length,
        hasPreviousPage: start > 0,
        startCursor: edges.at(0)?.cursor ?? null,
        endCursor: edges.at(-1)?.cursor ?? null,
      },
    };
  });
}

/** The wrapper of a cancelled request never settles. */
function request<T>(
  url: string,
  respond: () => T,
): ItemCleanupPair<PromiseWrapper<T>> {
  log('request-start', url);
  let ended = false;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const promise = new Promise<T>((resolve, reject) => {
    timer = setTimeout(() => {
      ended = true;
      try {
        const body = respond();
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
