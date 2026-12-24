import type { ItemCleanupPair } from '@isograph/disposable-types';
import { brand, type PromiseWrapper, wrapPromise } from '@isograph/runtime';
import type {
  Assassination,
  Death,
  DeathReason,
  Medical,
  Name,
  President,
  PresidentNumber,
  Resignation,
  TermEnd,
  Year,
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

function president(
  presidentNumber: number,
  name: string,
  start: number,
  end: number,
  termEnd: TermEnd,
  portraitUrl: string,
  portraitCredit: string,
): President {
  return brand<President>({
    number: brand<PresidentNumber>(presidentNumber),
    name: brand<Name>(name),
    portraitUrl,
    portraitCredit,
    start: brand<Year>(start),
    end: brand<Year>(end),
    termEnd,
  });
}

/** `CREDITS.md` lists the source of each portrait. */
const presidents: ReadonlyArray<President> = [
  president(
    1,
    'George Washington',
    1789,
    1797,
    completed,
    washington,
    'Painted by Gilbert Stuart in 1803',
  ),
  president(
    2,
    'John Adams',
    1797,
    1801,
    completed,
    adams,
    'Painted by Gilbert Stuart, about 1800 to 1815',
  ),
  president(
    3,
    'Thomas Jefferson',
    1801,
    1809,
    completed,
    jefferson,
    'Painted by Rembrandt Peale in 1800',
  ),
  president(
    4,
    'James Madison',
    1809,
    1817,
    completed,
    madison,
    'Painted by John Vanderlyn in 1816',
  ),
  president(
    5,
    'James Monroe',
    1817,
    1825,
    completed,
    monroe,
    'Painted by Samuel F. B. Morse, about 1819',
  ),
  president(
    6,
    'John Quincy Adams',
    1825,
    1829,
    completed,
    quincyAdams,
    'Painted by George P. A. Healy in 1858',
  ),
  president(
    7,
    'Andrew Jackson',
    1829,
    1837,
    completed,
    jackson,
    'Painted by Ralph E. W. Earl',
  ),
  president(
    8,
    'Martin Van Buren',
    1837,
    1841,
    completed,
    vanBuren,
    'Painted by George P. A. Healy in 1858',
  ),
  president(
    9,
    'William Henry Harrison',
    1841,
    1841,
    diedInOffice(
      'April 4, 1841',
      'John Tyler',
      medical('His doctors diagnosed pneumonia'),
    ),
    harrison,
    'Painted by Albert Gallatin Hoit in 1840',
  ),
  president(
    10,
    'John Tyler',
    1841,
    1845,
    completed,
    tyler,
    'Painted by George P. A. Healy in 1859',
  ),
  president(
    11,
    'James K. Polk',
    1845,
    1849,
    completed,
    polk,
    'Painted by George P. A. Healy in January and February 1846',
  ),
  president(
    12,
    'Zachary Taylor',
    1849,
    1850,
    diedInOffice(
      'July 9, 1850',
      'Millard Fillmore',
      medical('His doctors diagnosed acute gastroenteritis'),
    ),
    taylor,
    'Painted by Joseph Henry Bush in 1848',
  ),
  president(
    13,
    'Millard Fillmore',
    1850,
    1853,
    completed,
    fillmore,
    'Painted by George P. A. Healy in 1857',
  ),
  president(
    14,
    'Franklin Pierce',
    1853,
    1857,
    completed,
    pierce,
    'Painted by George P. A. Healy in 1858',
  ),
  president(
    15,
    'James Buchanan',
    1857,
    1861,
    completed,
    buchanan,
    'Painted by George P. A. Healy in 1859',
  ),
  president(
    16,
    'Abraham Lincoln',
    1861,
    1865,
    diedInOffice(
      'April 15, 1865',
      'Andrew Johnson',
      assassination('John Wilkes Booth'),
    ),
    lincoln,
    'Painted by George P. A. Healy in 1869',
  ),
  president(
    17,
    'Andrew Johnson',
    1865,
    1869,
    completed,
    johnson,
    'Painted by Washington Bogart Cooper, after 1866',
  ),
  president(
    18,
    'Ulysses S. Grant',
    1869,
    1877,
    completed,
    grant,
    'Painted by Thomas Le Clear, between 1875 and 1885',
  ),
  president(
    19,
    'Rutherford B. Hayes',
    1877,
    1881,
    completed,
    hayes,
    'Painted by Daniel Huntington in 1884',
  ),
  president(
    20,
    'James A. Garfield',
    1881,
    1881,
    diedInOffice(
      'September 19, 1881',
      'Chester A. Arthur',
      assassination('Charles Guiteau'),
    ),
    garfield,
    'Painted by Calvin Curtis in 1881',
  ),
  president(
    21,
    'Chester A. Arthur',
    1881,
    1885,
    completed,
    arthur,
    'Painted by Daniel Huntington in 1885',
  ),
  president(
    22,
    'Grover Cleveland',
    1885,
    1889,
    completed,
    cleveland,
    'Painted by Eastman Johnson in 1884',
  ),
  president(
    23,
    'Benjamin Harrison',
    1889,
    1893,
    completed,
    benjaminHarrison,
    'Painted by Eastman Johnson in 1895',
  ),
  president(
    24,
    'Grover Cleveland',
    1893,
    1897,
    completed,
    cleveland,
    'Painted by Eastman Johnson in 1884',
  ),
  president(
    25,
    'William McKinley',
    1897,
    1901,
    diedInOffice(
      'September 14, 1901',
      'Theodore Roosevelt',
      assassination('Leon Czolgosz'),
    ),
    mckinley,
    'Painted by Harriet Anderson Stubbs Murphy in 1902',
  ),
  president(
    26,
    'Theodore Roosevelt',
    1901,
    1909,
    completed,
    roosevelt,
    'Painted by John Singer Sargent in 1903',
  ),
  president(
    27,
    'William Howard Taft',
    1909,
    1913,
    completed,
    taft,
    'Painted by Anders Zorn in 1911',
  ),
  president(
    28,
    'Woodrow Wilson',
    1913,
    1921,
    completed,
    wilson,
    'Painted by Frank Graham Cootes in 1913',
  ),
  president(
    29,
    'Warren G. Harding',
    1921,
    1923,
    diedInOffice(
      'August 2, 1923',
      'Calvin Coolidge',
      medical('Likely a heart attack'),
    ),
    harding,
    'Painted by Edmund Hodgson Smart in June 1922',
  ),
  president(
    30,
    'Calvin Coolidge',
    1923,
    1929,
    completed,
    coolidge,
    'Painted by Philip de László in 1926',
  ),
  president(
    31,
    'Herbert Hoover',
    1929,
    1933,
    completed,
    hoover,
    'Painted by Edmund Charles Tarbell in 1921',
  ),
  president(
    32,
    'Franklin D. Roosevelt',
    1933,
    1945,
    diedInOffice(
      'April 12, 1945',
      'Harry S. Truman',
      medical('Cerebral hemorrhage'),
    ),
    franklinRoosevelt,
    'Painted by Douglas Chandor in 1945',
  ),
  president(
    33,
    'Harry S. Truman',
    1945,
    1953,
    completed,
    truman,
    'Painted by Greta Kempton in 1947',
  ),
  president(
    34,
    'Dwight D. Eisenhower',
    1953,
    1961,
    completed,
    eisenhower,
    'Painted by Thomas Edgar Stephens in 1947',
  ),
  president(
    35,
    'John F. Kennedy',
    1961,
    1963,
    diedInOffice(
      'November 22, 1963',
      'Lyndon B. Johnson',
      assassination('Lee Harvey Oswald'),
    ),
    kennedy,
    'Painted by Aaron Shikler in 1970',
  ),
  president(
    36,
    'Lyndon B. Johnson',
    1963,
    1969,
    completed,
    lyndonJohnson,
    'Painted by Elizabeth Shoumatoff in 1968',
  ),
  president(
    37,
    'Richard Nixon',
    1969,
    1974,
    nixonResignation,
    nixon,
    'Painted by James Anthony Wills in 1984',
  ),
];

const presidentWithNumber = (presidentNumber: number): President | null =>
  presidents.find((president) => president.number === presidentNumber) ?? null;

type Route = {
  readonly pattern: RegExp;
  readonly answer: (parameter: number) => President | null;
};

// A predecessor or a successor is a request for the relationship: the caller
// does not compute the other president's number.
const routes: ReadonlyArray<Route> = [
  { pattern: /^\/presidents\/(\d+)$/, answer: presidentWithNumber },
  {
    pattern: /^\/presidents\/(\d+)\/predecessor$/,
    answer: (presidentNumber) => presidentWithNumber(presidentNumber - 1),
  },
  {
    pattern: /^\/presidents\/(\d+)\/successor$/,
    answer: (presidentNumber) => presidentWithNumber(presidentNumber + 1),
  },
];

function respond(url: string): President | null {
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

export function fetchPresidents(numbers: ReadonlyArray<PresidentNumber>) {
  return request(`/presidents?numbers=${numbers.join(',')}`, () =>
    presidents.filter(({ number }) => numbers.includes(number)),
  );
}

function known(
  texts: ReadonlyMap<string, string>,
  presidentNumber: PresidentNumber,
) {
  const name = presidentWithNumber(presidentNumber)?.name;
  const text = name == null ? null : texts.get(name);
  if (text == null)
    throw new Error(`Nothing is known about ${presidentNumber}.`);
  return text;
}

export function fetchFunFact(presidentNumber: PresidentNumber) {
  return request(`/presidents/${presidentNumber}/fun-fact`, () => {
    // One request in ten fails so that the demo shows "Try again".
    if (Math.random() < 0.1) throw new Error('The fun fact request failed.');
    return known(funFacts, presidentNumber);
  });
}

export function fetchBirthplace(presidentNumber: PresidentNumber) {
  return request(`/presidents/${presidentNumber}/birthplace`, () =>
    known(birthplaces, presidentNumber),
  );
}

export function fetchFacts(presidentNumber: PresidentNumber) {
  return request(`/presidents/${presidentNumber}/facts`, () => {
    // One request in ten fails so that the demo shows "Try again".
    if (Math.random() < 0.1) throw new Error('The facts request failed.');
    return {
      birthplace: known(birthplaces, presidentNumber),
      funFact: known(funFacts, presidentNumber),
    };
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
    'Grover Cleveland married in the Blue Room of the White House in 1886.',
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

type FakeEdge = { readonly cursor: string; readonly node: President };

export type FakeConnection = {
  readonly edges: ReadonlyArray<FakeEdge>;
  readonly pageInfo: {
    readonly hasNextPage: boolean;
    readonly hasPreviousPage: boolean;
    readonly startCursor: string | null;
    readonly endCursor: string | null;
  };
};

const cursorOf = ({ number }: President): string => btoa(`president:${number}`);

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
