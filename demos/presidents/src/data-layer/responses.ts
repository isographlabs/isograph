// `CREDITS.md` lists the source of each portrait.
import washingtonPortrait from './portraits/01-washington.webp';
import adamsPortrait from './portraits/02-adams.webp';
import jeffersonPortrait from './portraits/03-jefferson.webp';
import madisonPortrait from './portraits/04-madison.webp';
import monroePortrait from './portraits/05-monroe.webp';
import quincyAdamsPortrait from './portraits/06-quincy-adams.webp';
import jacksonPortrait from './portraits/07-jackson.webp';
import vanBurenPortrait from './portraits/08-van-buren.webp';
import harrisonPortrait from './portraits/09-harrison.webp';
import tylerPortrait from './portraits/10-tyler.webp';
import polkPortrait from './portraits/11-polk.webp';
import taylorPortrait from './portraits/12-taylor.webp';
import fillmorePortrait from './portraits/13-fillmore.webp';
import piercePortrait from './portraits/14-pierce.webp';
import buchananPortrait from './portraits/15-buchanan.webp';
import lincolnPortrait from './portraits/16-lincoln.webp';
import johnsonPortrait from './portraits/17-johnson.webp';
import grantPortrait from './portraits/18-grant.webp';
import hayesPortrait from './portraits/19-hayes.webp';
import garfieldPortrait from './portraits/20-garfield.webp';
import arthurPortrait from './portraits/21-arthur.webp';
import clevelandPortrait from './portraits/22-cleveland.webp';
import benjaminHarrisonPortrait from './portraits/23-benjamin-harrison.webp';
import mckinleyPortrait from './portraits/25-mckinley.webp';
import rooseveltPortrait from './portraits/26-roosevelt.webp';
import taftPortrait from './portraits/27-taft.webp';
import wilsonPortrait from './portraits/28-wilson.webp';
import hardingPortrait from './portraits/29-harding.webp';
import coolidgePortrait from './portraits/30-coolidge.webp';
import hooverPortrait from './portraits/31-hoover.webp';
import franklinRooseveltPortrait from './portraits/32-franklin-roosevelt.webp';
import trumanPortrait from './portraits/33-truman.webp';
import eisenhowerPortrait from './portraits/34-eisenhower.webp';
import kennedyPortrait from './portraits/35-kennedy.webp';
import lyndonJohnsonPortrait from './portraits/36-lyndon-johnson.webp';
import nixonPortrait from './portraits/37-nixon.webp';

const term1 = {
  number: 1,
  start: 1789,
  end: 1797,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'George Washington',
      name: 'George Washington',
      portraitUrl: washingtonPortrait,
      portraitCredit: 'Painted by Gilbert Stuart in 1803',
      terms: [{ kind: 'TermRef.Id', value: 1 }],
    },
  },
};

const term2 = {
  number: 2,
  start: 1797,
  end: 1801,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'John Adams',
      name: 'John Adams',
      portraitUrl: adamsPortrait,
      portraitCredit: 'Painted by Gilbert Stuart, about 1800 to 1815',
      terms: [{ kind: 'TermRef.Id', value: 2 }],
    },
  },
};

const term3 = {
  number: 3,
  start: 1801,
  end: 1809,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Thomas Jefferson',
      name: 'Thomas Jefferson',
      portraitUrl: jeffersonPortrait,
      portraitCredit: 'Painted by Rembrandt Peale in 1800',
      terms: [{ kind: 'TermRef.Id', value: 3 }],
    },
  },
};

const term4 = {
  number: 4,
  start: 1809,
  end: 1817,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'James Madison',
      name: 'James Madison',
      portraitUrl: madisonPortrait,
      portraitCredit: 'Painted by John Vanderlyn in 1816',
      terms: [{ kind: 'TermRef.Id', value: 4 }],
    },
  },
};

const term5 = {
  number: 5,
  start: 1817,
  end: 1825,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'James Monroe',
      name: 'James Monroe',
      portraitUrl: monroePortrait,
      portraitCredit: 'Painted by Samuel F. B. Morse, about 1819',
      terms: [{ kind: 'TermRef.Id', value: 5 }],
    },
  },
};

const term6 = {
  number: 6,
  start: 1825,
  end: 1829,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'John Quincy Adams',
      name: 'John Quincy Adams',
      portraitUrl: quincyAdamsPortrait,
      portraitCredit: 'Painted by George P. A. Healy in 1858',
      terms: [{ kind: 'TermRef.Id', value: 6 }],
    },
  },
};

const term7 = {
  number: 7,
  start: 1829,
  end: 1837,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Andrew Jackson',
      name: 'Andrew Jackson',
      portraitUrl: jacksonPortrait,
      portraitCredit: 'Painted by Ralph E. W. Earl',
      terms: [{ kind: 'TermRef.Id', value: 7 }],
    },
  },
};

const term8 = {
  number: 8,
  start: 1837,
  end: 1841,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Martin Van Buren',
      name: 'Martin Van Buren',
      portraitUrl: vanBurenPortrait,
      portraitCredit: 'Painted by George P. A. Healy in 1858',
      terms: [{ kind: 'TermRef.Id', value: 8 }],
    },
  },
};

const term9 = {
  number: 9,
  start: 1841,
  end: 1841,
  termEnd: {
    kind: 'TermEnd.DiedInOffice',
    value: {
      date: 'April 4, 1841',
      successorName: 'John Tyler',
      reason: {
        kind: 'DeathReason.Medical',
        value: { reason: 'His doctors diagnosed pneumonia' },
      },
    },
  },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'William Henry Harrison',
      name: 'William Henry Harrison',
      portraitUrl: harrisonPortrait,
      portraitCredit: 'Painted by Albert Gallatin Hoit in 1840',
      terms: [{ kind: 'TermRef.Id', value: 9 }],
    },
  },
};

const term10 = {
  number: 10,
  start: 1841,
  end: 1845,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'John Tyler',
      name: 'John Tyler',
      portraitUrl: tylerPortrait,
      portraitCredit: 'Painted by George P. A. Healy in 1859',
      terms: [{ kind: 'TermRef.Id', value: 10 }],
    },
  },
};

const term11 = {
  number: 11,
  start: 1845,
  end: 1849,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'James K. Polk',
      name: 'James K. Polk',
      portraitUrl: polkPortrait,
      portraitCredit:
        'Painted by George P. A. Healy in January and February 1846',
      terms: [{ kind: 'TermRef.Id', value: 11 }],
    },
  },
};

const term12 = {
  number: 12,
  start: 1849,
  end: 1850,
  termEnd: {
    kind: 'TermEnd.DiedInOffice',
    value: {
      date: 'July 9, 1850',
      successorName: 'Millard Fillmore',
      reason: {
        kind: 'DeathReason.Medical',
        value: { reason: 'His doctors diagnosed acute gastroenteritis' },
      },
    },
  },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Zachary Taylor',
      name: 'Zachary Taylor',
      portraitUrl: taylorPortrait,
      portraitCredit: 'Painted by Joseph Henry Bush in 1848',
      terms: [{ kind: 'TermRef.Id', value: 12 }],
    },
  },
};

const term13 = {
  number: 13,
  start: 1850,
  end: 1853,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Millard Fillmore',
      name: 'Millard Fillmore',
      portraitUrl: fillmorePortrait,
      portraitCredit: 'Painted by George P. A. Healy in 1857',
      terms: [{ kind: 'TermRef.Id', value: 13 }],
    },
  },
};

const term14 = {
  number: 14,
  start: 1853,
  end: 1857,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Franklin Pierce',
      name: 'Franklin Pierce',
      portraitUrl: piercePortrait,
      portraitCredit: 'Painted by George P. A. Healy in 1858',
      terms: [{ kind: 'TermRef.Id', value: 14 }],
    },
  },
};

const term15 = {
  number: 15,
  start: 1857,
  end: 1861,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'James Buchanan',
      name: 'James Buchanan',
      portraitUrl: buchananPortrait,
      portraitCredit: 'Painted by George P. A. Healy in 1859',
      terms: [{ kind: 'TermRef.Id', value: 15 }],
    },
  },
};

const term16 = {
  number: 16,
  start: 1861,
  end: 1865,
  termEnd: {
    kind: 'TermEnd.DiedInOffice',
    value: {
      date: 'April 15, 1865',
      successorName: 'Andrew Johnson',
      reason: {
        kind: 'DeathReason.Assassination',
        value: { assassin: 'John Wilkes Booth' },
      },
    },
  },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Abraham Lincoln',
      name: 'Abraham Lincoln',
      portraitUrl: lincolnPortrait,
      portraitCredit: 'Painted by George P. A. Healy in 1869',
      terms: [{ kind: 'TermRef.Id', value: 16 }],
    },
  },
};

const term17 = {
  number: 17,
  start: 1865,
  end: 1869,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Andrew Johnson',
      name: 'Andrew Johnson',
      portraitUrl: johnsonPortrait,
      portraitCredit: 'Painted by Washington Bogart Cooper, after 1866',
      terms: [{ kind: 'TermRef.Id', value: 17 }],
    },
  },
};

const term18 = {
  number: 18,
  start: 1869,
  end: 1877,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Ulysses S. Grant',
      name: 'Ulysses S. Grant',
      portraitUrl: grantPortrait,
      portraitCredit: 'Painted by Thomas Le Clear, between 1875 and 1885',
      terms: [{ kind: 'TermRef.Id', value: 18 }],
    },
  },
};

const term19 = {
  number: 19,
  start: 1877,
  end: 1881,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Rutherford B. Hayes',
      name: 'Rutherford B. Hayes',
      portraitUrl: hayesPortrait,
      portraitCredit: 'Painted by Daniel Huntington in 1884',
      terms: [{ kind: 'TermRef.Id', value: 19 }],
    },
  },
};

const term20 = {
  number: 20,
  start: 1881,
  end: 1881,
  termEnd: {
    kind: 'TermEnd.DiedInOffice',
    value: {
      date: 'September 19, 1881',
      successorName: 'Chester A. Arthur',
      reason: {
        kind: 'DeathReason.Assassination',
        value: { assassin: 'Charles Guiteau' },
      },
    },
  },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'James A. Garfield',
      name: 'James A. Garfield',
      portraitUrl: garfieldPortrait,
      portraitCredit: 'Painted by Calvin Curtis in 1881',
      terms: [{ kind: 'TermRef.Id', value: 20 }],
    },
  },
};

const term21 = {
  number: 21,
  start: 1881,
  end: 1885,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Chester A. Arthur',
      name: 'Chester A. Arthur',
      portraitUrl: arthurPortrait,
      portraitCredit: 'Painted by Daniel Huntington in 1885',
      terms: [{ kind: 'TermRef.Id', value: 21 }],
    },
  },
};

const term22 = {
  number: 22,
  start: 1885,
  end: 1889,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Grover Cleveland',
      name: 'Grover Cleveland',
      portraitUrl: clevelandPortrait,
      portraitCredit: 'Painted by Eastman Johnson in 1884',
      terms: [
        { kind: 'TermRef.Id', value: 22 },
        { kind: 'TermRef.Id', value: 24 },
      ],
    },
  },
};

const term23 = {
  number: 23,
  start: 1889,
  end: 1893,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Benjamin Harrison',
      name: 'Benjamin Harrison',
      portraitUrl: benjaminHarrisonPortrait,
      portraitCredit: 'Painted by Eastman Johnson in 1895',
      terms: [{ kind: 'TermRef.Id', value: 23 }],
    },
  },
};

const term24 = {
  number: 24,
  start: 1893,
  end: 1897,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Grover Cleveland',
      name: 'Grover Cleveland',
      portraitUrl: clevelandPortrait,
      portraitCredit: 'Painted by Eastman Johnson in 1884',
      terms: [
        { kind: 'TermRef.Id', value: 22 },
        { kind: 'TermRef.Id', value: 24 },
      ],
    },
  },
};

const term25 = {
  number: 25,
  start: 1897,
  end: 1901,
  termEnd: {
    kind: 'TermEnd.DiedInOffice',
    value: {
      date: 'September 14, 1901',
      successorName: 'Theodore Roosevelt',
      reason: {
        kind: 'DeathReason.Assassination',
        value: { assassin: 'Leon Czolgosz' },
      },
    },
  },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'William McKinley',
      name: 'William McKinley',
      portraitUrl: mckinleyPortrait,
      portraitCredit: 'Painted by Harriet Anderson Stubbs Murphy in 1902',
      terms: [{ kind: 'TermRef.Id', value: 25 }],
    },
  },
};

const term26 = {
  number: 26,
  start: 1901,
  end: 1909,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Theodore Roosevelt',
      name: 'Theodore Roosevelt',
      portraitUrl: rooseveltPortrait,
      portraitCredit: 'Painted by John Singer Sargent in 1903',
      terms: [{ kind: 'TermRef.Id', value: 26 }],
    },
  },
};

const term27 = {
  number: 27,
  start: 1909,
  end: 1913,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'William Howard Taft',
      name: 'William Howard Taft',
      portraitUrl: taftPortrait,
      portraitCredit: 'Painted by Anders Zorn in 1911',
      terms: [{ kind: 'TermRef.Id', value: 27 }],
    },
  },
};

const term28 = {
  number: 28,
  start: 1913,
  end: 1921,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Woodrow Wilson',
      name: 'Woodrow Wilson',
      portraitUrl: wilsonPortrait,
      portraitCredit: 'Painted by Frank Graham Cootes in 1913',
      terms: [{ kind: 'TermRef.Id', value: 28 }],
    },
  },
};

const term29 = {
  number: 29,
  start: 1921,
  end: 1923,
  termEnd: {
    kind: 'TermEnd.DiedInOffice',
    value: {
      date: 'August 2, 1923',
      successorName: 'Calvin Coolidge',
      reason: {
        kind: 'DeathReason.Medical',
        value: { reason: 'Likely a heart attack' },
      },
    },
  },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Warren G. Harding',
      name: 'Warren G. Harding',
      portraitUrl: hardingPortrait,
      portraitCredit: 'Painted by Edmund Hodgson Smart in June 1922',
      terms: [{ kind: 'TermRef.Id', value: 29 }],
    },
  },
};

const term30 = {
  number: 30,
  start: 1923,
  end: 1929,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Calvin Coolidge',
      name: 'Calvin Coolidge',
      portraitUrl: coolidgePortrait,
      portraitCredit: 'Painted by Philip de László in 1926',
      terms: [{ kind: 'TermRef.Id', value: 30 }],
    },
  },
};

const term31 = {
  number: 31,
  start: 1929,
  end: 1933,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Herbert Hoover',
      name: 'Herbert Hoover',
      portraitUrl: hooverPortrait,
      portraitCredit: 'Painted by Edmund Charles Tarbell in 1921',
      terms: [{ kind: 'TermRef.Id', value: 31 }],
    },
  },
};

const term32 = {
  number: 32,
  start: 1933,
  end: 1945,
  termEnd: {
    kind: 'TermEnd.DiedInOffice',
    value: {
      date: 'April 12, 1945',
      successorName: 'Harry S. Truman',
      reason: {
        kind: 'DeathReason.Medical',
        value: { reason: 'Cerebral hemorrhage' },
      },
    },
  },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Franklin D. Roosevelt',
      name: 'Franklin D. Roosevelt',
      portraitUrl: franklinRooseveltPortrait,
      portraitCredit: 'Painted by Douglas Chandor in 1945',
      terms: [{ kind: 'TermRef.Id', value: 32 }],
    },
  },
};

const term33 = {
  number: 33,
  start: 1945,
  end: 1953,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Harry S. Truman',
      name: 'Harry S. Truman',
      portraitUrl: trumanPortrait,
      portraitCredit: 'Painted by Greta Kempton in 1947',
      terms: [{ kind: 'TermRef.Id', value: 33 }],
    },
  },
};

const term34 = {
  number: 34,
  start: 1953,
  end: 1961,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Dwight D. Eisenhower',
      name: 'Dwight D. Eisenhower',
      portraitUrl: eisenhowerPortrait,
      portraitCredit: 'Painted by Thomas Edgar Stephens in 1947',
      terms: [{ kind: 'TermRef.Id', value: 34 }],
    },
  },
};

const term35 = {
  number: 35,
  start: 1961,
  end: 1963,
  termEnd: {
    kind: 'TermEnd.DiedInOffice',
    value: {
      date: 'November 22, 1963',
      successorName: 'Lyndon B. Johnson',
      reason: {
        kind: 'DeathReason.Assassination',
        value: { assassin: 'Lee Harvey Oswald' },
      },
    },
  },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'John F. Kennedy',
      name: 'John F. Kennedy',
      portraitUrl: kennedyPortrait,
      portraitCredit: 'Painted by Aaron Shikler in 1970',
      terms: [{ kind: 'TermRef.Id', value: 35 }],
    },
  },
};

const term36 = {
  number: 36,
  start: 1963,
  end: 1969,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Lyndon B. Johnson',
      name: 'Lyndon B. Johnson',
      portraitUrl: lyndonJohnsonPortrait,
      portraitCredit: 'Painted by Elizabeth Shoumatoff in 1968',
      terms: [{ kind: 'TermRef.Id', value: 36 }],
    },
  },
};

const term37 = {
  number: 37,
  start: 1969,
  end: 1974,
  termEnd: {
    kind: 'TermEnd.Resigned',
    value: {
      effectiveDate: 'August 9, 1974',
      letterUrl:
        'https://www.archives.gov/files/historical-docs/doc-content/images/nixon-resignation-letter.pdf',
    },
  },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 'Richard Nixon',
      name: 'Richard Nixon',
      portraitUrl: nixonPortrait,
      portraitCredit: 'Painted by James Anthony Wills in 1984',
      terms: [{ kind: 'TermRef.Id', value: 37 }],
    },
  },
};

export const terms = [
  term1,
  term2,
  term3,
  term4,
  term5,
  term6,
  term7,
  term8,
  term9,
  term10,
  term11,
  term12,
  term13,
  term14,
  term15,
  term16,
  term17,
  term18,
  term19,
  term20,
  term21,
  term22,
  term23,
  term24,
  term25,
  term26,
  term27,
  term28,
  term29,
  term30,
  term31,
  term32,
  term33,
  term34,
  term35,
  term36,
  term37,
];

const washington = {
  id: 'George Washington',
  name: 'George Washington',
  portraitUrl: washingtonPortrait,
  portraitCredit: 'Painted by Gilbert Stuart in 1803',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 1,
        start: 1789,
        end: 1797,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'George Washington' },
      },
    },
  ],
};

const adams = {
  id: 'John Adams',
  name: 'John Adams',
  portraitUrl: adamsPortrait,
  portraitCredit: 'Painted by Gilbert Stuart, about 1800 to 1815',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 2,
        start: 1797,
        end: 1801,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'John Adams' },
      },
    },
  ],
};

const jefferson = {
  id: 'Thomas Jefferson',
  name: 'Thomas Jefferson',
  portraitUrl: jeffersonPortrait,
  portraitCredit: 'Painted by Rembrandt Peale in 1800',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 3,
        start: 1801,
        end: 1809,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Thomas Jefferson' },
      },
    },
  ],
};

const madison = {
  id: 'James Madison',
  name: 'James Madison',
  portraitUrl: madisonPortrait,
  portraitCredit: 'Painted by John Vanderlyn in 1816',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 4,
        start: 1809,
        end: 1817,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'James Madison' },
      },
    },
  ],
};

const monroe = {
  id: 'James Monroe',
  name: 'James Monroe',
  portraitUrl: monroePortrait,
  portraitCredit: 'Painted by Samuel F. B. Morse, about 1819',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 5,
        start: 1817,
        end: 1825,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'James Monroe' },
      },
    },
  ],
};

const quincyAdams = {
  id: 'John Quincy Adams',
  name: 'John Quincy Adams',
  portraitUrl: quincyAdamsPortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1858',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 6,
        start: 1825,
        end: 1829,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'John Quincy Adams' },
      },
    },
  ],
};

const jackson = {
  id: 'Andrew Jackson',
  name: 'Andrew Jackson',
  portraitUrl: jacksonPortrait,
  portraitCredit: 'Painted by Ralph E. W. Earl',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 7,
        start: 1829,
        end: 1837,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Andrew Jackson' },
      },
    },
  ],
};

const vanBuren = {
  id: 'Martin Van Buren',
  name: 'Martin Van Buren',
  portraitUrl: vanBurenPortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1858',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 8,
        start: 1837,
        end: 1841,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Martin Van Buren' },
      },
    },
  ],
};

const harrison = {
  id: 'William Henry Harrison',
  name: 'William Henry Harrison',
  portraitUrl: harrisonPortrait,
  portraitCredit: 'Painted by Albert Gallatin Hoit in 1840',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 9,
        start: 1841,
        end: 1841,
        termEnd: {
          kind: 'TermEnd.DiedInOffice',
          value: {
            date: 'April 4, 1841',
            successorName: 'John Tyler',
            reason: {
              kind: 'DeathReason.Medical',
              value: { reason: 'His doctors diagnosed pneumonia' },
            },
          },
        },
        president: { kind: 'PresidentRef.Id', value: 'William Henry Harrison' },
      },
    },
  ],
};

const tyler = {
  id: 'John Tyler',
  name: 'John Tyler',
  portraitUrl: tylerPortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1859',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 10,
        start: 1841,
        end: 1845,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'John Tyler' },
      },
    },
  ],
};

const polk = {
  id: 'James K. Polk',
  name: 'James K. Polk',
  portraitUrl: polkPortrait,
  portraitCredit: 'Painted by George P. A. Healy in January and February 1846',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 11,
        start: 1845,
        end: 1849,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'James K. Polk' },
      },
    },
  ],
};

const taylor = {
  id: 'Zachary Taylor',
  name: 'Zachary Taylor',
  portraitUrl: taylorPortrait,
  portraitCredit: 'Painted by Joseph Henry Bush in 1848',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 12,
        start: 1849,
        end: 1850,
        termEnd: {
          kind: 'TermEnd.DiedInOffice',
          value: {
            date: 'July 9, 1850',
            successorName: 'Millard Fillmore',
            reason: {
              kind: 'DeathReason.Medical',
              value: { reason: 'His doctors diagnosed acute gastroenteritis' },
            },
          },
        },
        president: { kind: 'PresidentRef.Id', value: 'Zachary Taylor' },
      },
    },
  ],
};

const fillmore = {
  id: 'Millard Fillmore',
  name: 'Millard Fillmore',
  portraitUrl: fillmorePortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1857',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 13,
        start: 1850,
        end: 1853,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Millard Fillmore' },
      },
    },
  ],
};

const pierce = {
  id: 'Franklin Pierce',
  name: 'Franklin Pierce',
  portraitUrl: piercePortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1858',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 14,
        start: 1853,
        end: 1857,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Franklin Pierce' },
      },
    },
  ],
};

const buchanan = {
  id: 'James Buchanan',
  name: 'James Buchanan',
  portraitUrl: buchananPortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1859',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 15,
        start: 1857,
        end: 1861,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'James Buchanan' },
      },
    },
  ],
};

const lincoln = {
  id: 'Abraham Lincoln',
  name: 'Abraham Lincoln',
  portraitUrl: lincolnPortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1869',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 16,
        start: 1861,
        end: 1865,
        termEnd: {
          kind: 'TermEnd.DiedInOffice',
          value: {
            date: 'April 15, 1865',
            successorName: 'Andrew Johnson',
            reason: {
              kind: 'DeathReason.Assassination',
              value: { assassin: 'John Wilkes Booth' },
            },
          },
        },
        president: { kind: 'PresidentRef.Id', value: 'Abraham Lincoln' },
      },
    },
  ],
};

const johnson = {
  id: 'Andrew Johnson',
  name: 'Andrew Johnson',
  portraitUrl: johnsonPortrait,
  portraitCredit: 'Painted by Washington Bogart Cooper, after 1866',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 17,
        start: 1865,
        end: 1869,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Andrew Johnson' },
      },
    },
  ],
};

const grant = {
  id: 'Ulysses S. Grant',
  name: 'Ulysses S. Grant',
  portraitUrl: grantPortrait,
  portraitCredit: 'Painted by Thomas Le Clear, between 1875 and 1885',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 18,
        start: 1869,
        end: 1877,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Ulysses S. Grant' },
      },
    },
  ],
};

const hayes = {
  id: 'Rutherford B. Hayes',
  name: 'Rutherford B. Hayes',
  portraitUrl: hayesPortrait,
  portraitCredit: 'Painted by Daniel Huntington in 1884',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 19,
        start: 1877,
        end: 1881,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Rutherford B. Hayes' },
      },
    },
  ],
};

const garfield = {
  id: 'James A. Garfield',
  name: 'James A. Garfield',
  portraitUrl: garfieldPortrait,
  portraitCredit: 'Painted by Calvin Curtis in 1881',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 20,
        start: 1881,
        end: 1881,
        termEnd: {
          kind: 'TermEnd.DiedInOffice',
          value: {
            date: 'September 19, 1881',
            successorName: 'Chester A. Arthur',
            reason: {
              kind: 'DeathReason.Assassination',
              value: { assassin: 'Charles Guiteau' },
            },
          },
        },
        president: { kind: 'PresidentRef.Id', value: 'James A. Garfield' },
      },
    },
  ],
};

const arthur = {
  id: 'Chester A. Arthur',
  name: 'Chester A. Arthur',
  portraitUrl: arthurPortrait,
  portraitCredit: 'Painted by Daniel Huntington in 1885',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 21,
        start: 1881,
        end: 1885,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Chester A. Arthur' },
      },
    },
  ],
};

const cleveland = {
  id: 'Grover Cleveland',
  name: 'Grover Cleveland',
  portraitUrl: clevelandPortrait,
  portraitCredit: 'Painted by Eastman Johnson in 1884',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 22,
        start: 1885,
        end: 1889,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Grover Cleveland' },
      },
    },
    {
      kind: 'TermRef.Record',
      value: {
        number: 24,
        start: 1893,
        end: 1897,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Grover Cleveland' },
      },
    },
  ],
};

const benjaminHarrison = {
  id: 'Benjamin Harrison',
  name: 'Benjamin Harrison',
  portraitUrl: benjaminHarrisonPortrait,
  portraitCredit: 'Painted by Eastman Johnson in 1895',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 23,
        start: 1889,
        end: 1893,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Benjamin Harrison' },
      },
    },
  ],
};

const mckinley = {
  id: 'William McKinley',
  name: 'William McKinley',
  portraitUrl: mckinleyPortrait,
  portraitCredit: 'Painted by Harriet Anderson Stubbs Murphy in 1902',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 25,
        start: 1897,
        end: 1901,
        termEnd: {
          kind: 'TermEnd.DiedInOffice',
          value: {
            date: 'September 14, 1901',
            successorName: 'Theodore Roosevelt',
            reason: {
              kind: 'DeathReason.Assassination',
              value: { assassin: 'Leon Czolgosz' },
            },
          },
        },
        president: { kind: 'PresidentRef.Id', value: 'William McKinley' },
      },
    },
  ],
};

const roosevelt = {
  id: 'Theodore Roosevelt',
  name: 'Theodore Roosevelt',
  portraitUrl: rooseveltPortrait,
  portraitCredit: 'Painted by John Singer Sargent in 1903',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 26,
        start: 1901,
        end: 1909,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Theodore Roosevelt' },
      },
    },
  ],
};

const taft = {
  id: 'William Howard Taft',
  name: 'William Howard Taft',
  portraitUrl: taftPortrait,
  portraitCredit: 'Painted by Anders Zorn in 1911',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 27,
        start: 1909,
        end: 1913,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'William Howard Taft' },
      },
    },
  ],
};

const wilson = {
  id: 'Woodrow Wilson',
  name: 'Woodrow Wilson',
  portraitUrl: wilsonPortrait,
  portraitCredit: 'Painted by Frank Graham Cootes in 1913',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 28,
        start: 1913,
        end: 1921,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Woodrow Wilson' },
      },
    },
  ],
};

const harding = {
  id: 'Warren G. Harding',
  name: 'Warren G. Harding',
  portraitUrl: hardingPortrait,
  portraitCredit: 'Painted by Edmund Hodgson Smart in June 1922',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 29,
        start: 1921,
        end: 1923,
        termEnd: {
          kind: 'TermEnd.DiedInOffice',
          value: {
            date: 'August 2, 1923',
            successorName: 'Calvin Coolidge',
            reason: {
              kind: 'DeathReason.Medical',
              value: { reason: 'Likely a heart attack' },
            },
          },
        },
        president: { kind: 'PresidentRef.Id', value: 'Warren G. Harding' },
      },
    },
  ],
};

const coolidge = {
  id: 'Calvin Coolidge',
  name: 'Calvin Coolidge',
  portraitUrl: coolidgePortrait,
  portraitCredit: 'Painted by Philip de László in 1926',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 30,
        start: 1923,
        end: 1929,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Calvin Coolidge' },
      },
    },
  ],
};

const hoover = {
  id: 'Herbert Hoover',
  name: 'Herbert Hoover',
  portraitUrl: hooverPortrait,
  portraitCredit: 'Painted by Edmund Charles Tarbell in 1921',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 31,
        start: 1929,
        end: 1933,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Herbert Hoover' },
      },
    },
  ],
};

const franklinRoosevelt = {
  id: 'Franklin D. Roosevelt',
  name: 'Franklin D. Roosevelt',
  portraitUrl: franklinRooseveltPortrait,
  portraitCredit: 'Painted by Douglas Chandor in 1945',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 32,
        start: 1933,
        end: 1945,
        termEnd: {
          kind: 'TermEnd.DiedInOffice',
          value: {
            date: 'April 12, 1945',
            successorName: 'Harry S. Truman',
            reason: {
              kind: 'DeathReason.Medical',
              value: { reason: 'Cerebral hemorrhage' },
            },
          },
        },
        president: { kind: 'PresidentRef.Id', value: 'Franklin D. Roosevelt' },
      },
    },
  ],
};

const truman = {
  id: 'Harry S. Truman',
  name: 'Harry S. Truman',
  portraitUrl: trumanPortrait,
  portraitCredit: 'Painted by Greta Kempton in 1947',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 33,
        start: 1945,
        end: 1953,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Harry S. Truman' },
      },
    },
  ],
};

const eisenhower = {
  id: 'Dwight D. Eisenhower',
  name: 'Dwight D. Eisenhower',
  portraitUrl: eisenhowerPortrait,
  portraitCredit: 'Painted by Thomas Edgar Stephens in 1947',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 34,
        start: 1953,
        end: 1961,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Dwight D. Eisenhower' },
      },
    },
  ],
};

const kennedy = {
  id: 'John F. Kennedy',
  name: 'John F. Kennedy',
  portraitUrl: kennedyPortrait,
  portraitCredit: 'Painted by Aaron Shikler in 1970',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 35,
        start: 1961,
        end: 1963,
        termEnd: {
          kind: 'TermEnd.DiedInOffice',
          value: {
            date: 'November 22, 1963',
            successorName: 'Lyndon B. Johnson',
            reason: {
              kind: 'DeathReason.Assassination',
              value: { assassin: 'Lee Harvey Oswald' },
            },
          },
        },
        president: { kind: 'PresidentRef.Id', value: 'John F. Kennedy' },
      },
    },
  ],
};

const lyndonJohnson = {
  id: 'Lyndon B. Johnson',
  name: 'Lyndon B. Johnson',
  portraitUrl: lyndonJohnsonPortrait,
  portraitCredit: 'Painted by Elizabeth Shoumatoff in 1968',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 36,
        start: 1963,
        end: 1969,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 'Lyndon B. Johnson' },
      },
    },
  ],
};

const nixon = {
  id: 'Richard Nixon',
  name: 'Richard Nixon',
  portraitUrl: nixonPortrait,
  portraitCredit: 'Painted by James Anthony Wills in 1984',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        number: 37,
        start: 1969,
        end: 1974,
        termEnd: {
          kind: 'TermEnd.Resigned',
          value: {
            effectiveDate: 'August 9, 1974',
            letterUrl:
              'https://www.archives.gov/files/historical-docs/doc-content/images/nixon-resignation-letter.pdf',
          },
        },
        president: { kind: 'PresidentRef.Id', value: 'Richard Nixon' },
      },
    },
  ],
};

export const responses: Readonly<Record<string, unknown>> = {
  '/terms/1': { kind: 'Option.Some', value: term1 },
  '/terms/2': { kind: 'Option.Some', value: term2 },
  '/terms/3': { kind: 'Option.Some', value: term3 },
  '/terms/4': { kind: 'Option.Some', value: term4 },
  '/terms/5': { kind: 'Option.Some', value: term5 },
  '/terms/6': { kind: 'Option.Some', value: term6 },
  '/terms/7': { kind: 'Option.Some', value: term7 },
  '/terms/8': { kind: 'Option.Some', value: term8 },
  '/terms/9': { kind: 'Option.Some', value: term9 },
  '/terms/10': { kind: 'Option.Some', value: term10 },
  '/terms/11': { kind: 'Option.Some', value: term11 },
  '/terms/12': { kind: 'Option.Some', value: term12 },
  '/terms/13': { kind: 'Option.Some', value: term13 },
  '/terms/14': { kind: 'Option.Some', value: term14 },
  '/terms/15': { kind: 'Option.Some', value: term15 },
  '/terms/16': { kind: 'Option.Some', value: term16 },
  '/terms/17': { kind: 'Option.Some', value: term17 },
  '/terms/18': { kind: 'Option.Some', value: term18 },
  '/terms/19': { kind: 'Option.Some', value: term19 },
  '/terms/20': { kind: 'Option.Some', value: term20 },
  '/terms/21': { kind: 'Option.Some', value: term21 },
  '/terms/22': { kind: 'Option.Some', value: term22 },
  '/terms/23': { kind: 'Option.Some', value: term23 },
  '/terms/24': { kind: 'Option.Some', value: term24 },
  '/terms/25': { kind: 'Option.Some', value: term25 },
  '/terms/26': { kind: 'Option.Some', value: term26 },
  '/terms/27': { kind: 'Option.Some', value: term27 },
  '/terms/28': { kind: 'Option.Some', value: term28 },
  '/terms/29': { kind: 'Option.Some', value: term29 },
  '/terms/30': { kind: 'Option.Some', value: term30 },
  '/terms/31': { kind: 'Option.Some', value: term31 },
  '/terms/32': { kind: 'Option.Some', value: term32 },
  '/terms/33': { kind: 'Option.Some', value: term33 },
  '/terms/34': { kind: 'Option.Some', value: term34 },
  '/terms/35': { kind: 'Option.Some', value: term35 },
  '/terms/36': { kind: 'Option.Some', value: term36 },
  '/terms/37': { kind: 'Option.Some', value: term37 },
  '/terms/38': { kind: 'Option.None', value: null },

  '/terms/1/predecessor': { kind: 'Option.None', value: null },
  '/terms/2/predecessor': { kind: 'Option.Some', value: term1 },
  '/terms/3/predecessor': { kind: 'Option.Some', value: term2 },
  '/terms/4/predecessor': { kind: 'Option.Some', value: term3 },
  '/terms/5/predecessor': { kind: 'Option.Some', value: term4 },
  '/terms/6/predecessor': { kind: 'Option.Some', value: term5 },
  '/terms/7/predecessor': { kind: 'Option.Some', value: term6 },
  '/terms/8/predecessor': { kind: 'Option.Some', value: term7 },
  '/terms/9/predecessor': { kind: 'Option.Some', value: term8 },
  '/terms/10/predecessor': { kind: 'Option.Some', value: term9 },
  '/terms/11/predecessor': { kind: 'Option.Some', value: term10 },
  '/terms/12/predecessor': { kind: 'Option.Some', value: term11 },
  '/terms/13/predecessor': { kind: 'Option.Some', value: term12 },
  '/terms/14/predecessor': { kind: 'Option.Some', value: term13 },
  '/terms/15/predecessor': { kind: 'Option.Some', value: term14 },
  '/terms/16/predecessor': { kind: 'Option.Some', value: term15 },
  '/terms/17/predecessor': { kind: 'Option.Some', value: term16 },
  '/terms/18/predecessor': { kind: 'Option.Some', value: term17 },
  '/terms/19/predecessor': { kind: 'Option.Some', value: term18 },
  '/terms/20/predecessor': { kind: 'Option.Some', value: term19 },
  '/terms/21/predecessor': { kind: 'Option.Some', value: term20 },
  '/terms/22/predecessor': { kind: 'Option.Some', value: term21 },
  '/terms/23/predecessor': { kind: 'Option.Some', value: term22 },
  '/terms/24/predecessor': { kind: 'Option.Some', value: term23 },
  '/terms/25/predecessor': { kind: 'Option.Some', value: term24 },
  '/terms/26/predecessor': { kind: 'Option.Some', value: term25 },
  '/terms/27/predecessor': { kind: 'Option.Some', value: term26 },
  '/terms/28/predecessor': { kind: 'Option.Some', value: term27 },
  '/terms/29/predecessor': { kind: 'Option.Some', value: term28 },
  '/terms/30/predecessor': { kind: 'Option.Some', value: term29 },
  '/terms/31/predecessor': { kind: 'Option.Some', value: term30 },
  '/terms/32/predecessor': { kind: 'Option.Some', value: term31 },
  '/terms/33/predecessor': { kind: 'Option.Some', value: term32 },
  '/terms/34/predecessor': { kind: 'Option.Some', value: term33 },
  '/terms/35/predecessor': { kind: 'Option.Some', value: term34 },
  '/terms/36/predecessor': { kind: 'Option.Some', value: term35 },
  '/terms/37/predecessor': { kind: 'Option.Some', value: term36 },
  '/terms/38/predecessor': { kind: 'Option.Some', value: term37 },

  '/terms/1/successor': { kind: 'Option.Some', value: term2 },
  '/terms/2/successor': { kind: 'Option.Some', value: term3 },
  '/terms/3/successor': { kind: 'Option.Some', value: term4 },
  '/terms/4/successor': { kind: 'Option.Some', value: term5 },
  '/terms/5/successor': { kind: 'Option.Some', value: term6 },
  '/terms/6/successor': { kind: 'Option.Some', value: term7 },
  '/terms/7/successor': { kind: 'Option.Some', value: term8 },
  '/terms/8/successor': { kind: 'Option.Some', value: term9 },
  '/terms/9/successor': { kind: 'Option.Some', value: term10 },
  '/terms/10/successor': { kind: 'Option.Some', value: term11 },
  '/terms/11/successor': { kind: 'Option.Some', value: term12 },
  '/terms/12/successor': { kind: 'Option.Some', value: term13 },
  '/terms/13/successor': { kind: 'Option.Some', value: term14 },
  '/terms/14/successor': { kind: 'Option.Some', value: term15 },
  '/terms/15/successor': { kind: 'Option.Some', value: term16 },
  '/terms/16/successor': { kind: 'Option.Some', value: term17 },
  '/terms/17/successor': { kind: 'Option.Some', value: term18 },
  '/terms/18/successor': { kind: 'Option.Some', value: term19 },
  '/terms/19/successor': { kind: 'Option.Some', value: term20 },
  '/terms/20/successor': { kind: 'Option.Some', value: term21 },
  '/terms/21/successor': { kind: 'Option.Some', value: term22 },
  '/terms/22/successor': { kind: 'Option.Some', value: term23 },
  '/terms/23/successor': { kind: 'Option.Some', value: term24 },
  '/terms/24/successor': { kind: 'Option.Some', value: term25 },
  '/terms/25/successor': { kind: 'Option.Some', value: term26 },
  '/terms/26/successor': { kind: 'Option.Some', value: term27 },
  '/terms/27/successor': { kind: 'Option.Some', value: term28 },
  '/terms/28/successor': { kind: 'Option.Some', value: term29 },
  '/terms/29/successor': { kind: 'Option.Some', value: term30 },
  '/terms/30/successor': { kind: 'Option.Some', value: term31 },
  '/terms/31/successor': { kind: 'Option.Some', value: term32 },
  '/terms/32/successor': { kind: 'Option.Some', value: term33 },
  '/terms/33/successor': { kind: 'Option.Some', value: term34 },
  '/terms/34/successor': { kind: 'Option.Some', value: term35 },
  '/terms/35/successor': { kind: 'Option.Some', value: term36 },
  '/terms/36/successor': { kind: 'Option.Some', value: term37 },
  '/terms/37/successor': { kind: 'Option.None', value: null },
  '/terms/38/successor': { kind: 'Option.None', value: null },

  '/presidents': [
    washington,
    adams,
    jefferson,
    madison,
    monroe,
    quincyAdams,
    jackson,
    vanBuren,
    harrison,
    tyler,
    polk,
    taylor,
    fillmore,
    pierce,
    buchanan,
    lincoln,
    johnson,
    grant,
    hayes,
    garfield,
    arthur,
    cleveland,
    benjaminHarrison,
    mckinley,
    roosevelt,
    taft,
    wilson,
    harding,
    coolidge,
    hoover,
    franklinRoosevelt,
    truman,
    eisenhower,
    kennedy,
    lyndonJohnson,
    nixon,
  ],
  '/presidents/George%20Washington': washington,
  '/presidents/John%20Adams': adams,
  '/presidents/Thomas%20Jefferson': jefferson,
  '/presidents/James%20Madison': madison,
  '/presidents/James%20Monroe': monroe,
  '/presidents/John%20Quincy%20Adams': quincyAdams,
  '/presidents/Andrew%20Jackson': jackson,
  '/presidents/Martin%20Van%20Buren': vanBuren,
  '/presidents/William%20Henry%20Harrison': harrison,
  '/presidents/John%20Tyler': tyler,
  '/presidents/James%20K.%20Polk': polk,
  '/presidents/Zachary%20Taylor': taylor,
  '/presidents/Millard%20Fillmore': fillmore,
  '/presidents/Franklin%20Pierce': pierce,
  '/presidents/James%20Buchanan': buchanan,
  '/presidents/Abraham%20Lincoln': lincoln,
  '/presidents/Andrew%20Johnson': johnson,
  '/presidents/Ulysses%20S.%20Grant': grant,
  '/presidents/Rutherford%20B.%20Hayes': hayes,
  '/presidents/James%20A.%20Garfield': garfield,
  '/presidents/Chester%20A.%20Arthur': arthur,
  '/presidents/Grover%20Cleveland': cleveland,
  '/presidents/Benjamin%20Harrison': benjaminHarrison,
  '/presidents/William%20McKinley': mckinley,
  '/presidents/Theodore%20Roosevelt': roosevelt,
  '/presidents/William%20Howard%20Taft': taft,
  '/presidents/Woodrow%20Wilson': wilson,
  '/presidents/Warren%20G.%20Harding': harding,
  '/presidents/Calvin%20Coolidge': coolidge,
  '/presidents/Herbert%20Hoover': hoover,
  '/presidents/Franklin%20D.%20Roosevelt': franklinRoosevelt,
  '/presidents/Harry%20S.%20Truman': truman,
  '/presidents/Dwight%20D.%20Eisenhower': eisenhower,
  '/presidents/John%20F.%20Kennedy': kennedy,
  '/presidents/Lyndon%20B.%20Johnson': lyndonJohnson,
  '/presidents/Richard%20Nixon': nixon,

  '/fun-fact?id=George+Washington':
    'George Washington is the only president whom the electors chose unanimously.',
  '/fun-fact?id=John+Adams':
    'John Adams was the first president to live in the White House.',
  '/fun-fact?id=Thomas+Jefferson':
    'Thomas Jefferson wrote his own epitaph, and it does not mention that he was president.',
  '/fun-fact?id=James+Madison':
    'James Madison, at five feet four inches, was the shortest president.',
  '/fun-fact?id=James+Monroe':
    'James Monroe was the third president to die on Independence Day.',
  '/fun-fact?id=John+Quincy+Adams':
    'John Quincy Adams was the first president whose father had also been president.',
  '/fun-fact?id=Andrew+Jackson':
    'Andrew Jackson killed Charles Dickinson in a duel in 1806.',
  '/fun-fact?id=Martin+Van+Buren':
    'Martin Van Buren is the only president whose first language was not English. He grew up speaking Dutch.',
  '/fun-fact?id=William+Henry+Harrison':
    'William Henry Harrison died after 31 days in office, the shortest presidency.',
  '/fun-fact?id=John+Tyler':
    'John Tyler had 15 children, more than any other president.',
  '/fun-fact?id=James+K.+Polk':
    'James K. Polk promised to serve only one term, and he kept the promise.',
  '/fun-fact?id=Zachary+Taylor':
    'Zachary Taylor had never voted before 1848, the year he was elected president.',
  '/fun-fact?id=Millard+Fillmore':
    'Millard Fillmore was the last president who belonged to the Whig Party while in office.',
  '/fun-fact?id=Franklin+Pierce':
    'Franklin Pierce was the first president to deliver his inaugural address from memory.',
  '/fun-fact?id=James+Buchanan':
    'James Buchanan is the only president who never married.',
  '/fun-fact?id=Abraham+Lincoln':
    'Abraham Lincoln is the only president who held a patent. It covered a device that floats riverboats over shallow water.',
  '/fun-fact?id=Andrew+Johnson':
    'Andrew Johnson worked as a tailor before he entered politics.',
  '/fun-fact?id=Ulysses+S.+Grant':
    'Ulysses S. Grant was born Hiram Ulysses Grant.',
  '/fun-fact?id=Rutherford+B.+Hayes':
    'Rutherford B. Hayes was the first president to take the oath of office in the White House.',
  '/fun-fact?id=James+A.+Garfield':
    'James A. Garfield published his own proof of the Pythagorean theorem in 1876.',
  '/fun-fact?id=Chester+A.+Arthur':
    'Chester A. Arthur had the White House remodeled, with a fifty-foot glass screen by Louis Comfort Tiffany.',
  '/fun-fact?id=Grover+Cleveland':
    'Grover Cleveland married in the Blue Room of the White House in 1886, during his first term.',
  '/fun-fact?id=Benjamin+Harrison':
    'Benjamin Harrison brought electricity to the White House, but he and his wife feared the light switches.',
  '/fun-fact?id=William+McKinley':
    'William McKinley campaigned in 1896 from his front porch in Canton, Ohio.',
  '/fun-fact?id=Theodore+Roosevelt':
    'Theodore Roosevelt won the 1906 Nobel Peace Prize for helping to end the Russo-Japanese War.',
  '/fun-fact?id=William+Howard+Taft':
    'William Howard Taft is the only person to have been both president and chief justice.',
  '/fun-fact?id=Woodrow+Wilson':
    'Woodrow Wilson is the only president who earned a PhD.',
  '/fun-fact?id=Warren+G.+Harding':
    'Warren G. Harding was the first sitting senator elected president.',
  '/fun-fact?id=Calvin+Coolidge':
    'Calvin Coolidge is the only president born on Independence Day.',
  '/fun-fact?id=Herbert+Hoover':
    'Herbert Hoover developed gold mines in China before he entered politics.',
  '/fun-fact?id=Franklin+D.+Roosevelt':
    'Franklin D. Roosevelt is the only president who served more than two terms.',
  '/fun-fact?id=Harry+S.+Truman':
    'The S in Harry S. Truman does not stand for any one name.',
  '/fun-fact?id=Dwight+D.+Eisenhower':
    'Dwight D. Eisenhower had golf balls painted black so that he could see them against snow.',
  '/fun-fact?id=John+F.+Kennedy':
    'John F. Kennedy, at 43, was the youngest person elected president.',
  '/fun-fact?id=Lyndon+B.+Johnson':
    'Lyndon B. Johnson took the oath of office aboard Air Force One.',
  '/fun-fact?id=Richard+Nixon':
    'Richard Nixon was the first president to visit Israel.',

  '/birthplace?id=George+Washington': 'Westmoreland County, Virginia',
  '/birthplace?id=John+Adams': 'Braintree, Massachusetts',
  '/birthplace?id=Thomas+Jefferson': 'Shadwell, Virginia',
  '/birthplace?id=James+Madison': 'Port Conway, Virginia',
  '/birthplace?id=James+Monroe': 'Westmoreland County, Virginia',
  '/birthplace?id=John+Quincy+Adams': 'Braintree, Massachusetts',
  '/birthplace?id=Andrew+Jackson':
    'the Waxhaws, on the border of the Carolinas',
  '/birthplace?id=Martin+Van+Buren': 'Kinderhook, New York',
  '/birthplace?id=William+Henry+Harrison': 'Charles City County, Virginia',
  '/birthplace?id=John+Tyler': 'Charles City County, Virginia',
  '/birthplace?id=James+K.+Polk': 'Pineville, North Carolina',
  '/birthplace?id=Zachary+Taylor': 'Orange County, Virginia',
  '/birthplace?id=Millard+Fillmore': 'Cayuga County, New York',
  '/birthplace?id=Franklin+Pierce': 'Hillsborough, New Hampshire',
  '/birthplace?id=James+Buchanan': 'Cove Gap, Pennsylvania',
  '/birthplace?id=Abraham+Lincoln': 'Hodgenville, Kentucky',
  '/birthplace?id=Andrew+Johnson': 'Raleigh, North Carolina',
  '/birthplace?id=Ulysses+S.+Grant': 'Point Pleasant, Ohio',
  '/birthplace?id=Rutherford+B.+Hayes': 'Delaware, Ohio',
  '/birthplace?id=James+A.+Garfield': 'Moreland Hills, Ohio',
  '/birthplace?id=Chester+A.+Arthur': 'Fairfield, Vermont',
  '/birthplace?id=Grover+Cleveland': 'Caldwell, New Jersey',
  '/birthplace?id=Benjamin+Harrison': 'North Bend, Ohio',
  '/birthplace?id=William+McKinley': 'Niles, Ohio',
  '/birthplace?id=Theodore+Roosevelt': 'New York City',
  '/birthplace?id=William+Howard+Taft': 'Cincinnati, Ohio',
  '/birthplace?id=Woodrow+Wilson': 'Staunton, Virginia',
  '/birthplace?id=Warren+G.+Harding': 'Blooming Grove, Ohio',
  '/birthplace?id=Calvin+Coolidge': 'Plymouth Notch, Vermont',
  '/birthplace?id=Herbert+Hoover': 'West Branch, Iowa',
  '/birthplace?id=Franklin+D.+Roosevelt': 'Hyde Park, New York',
  '/birthplace?id=Harry+S.+Truman': 'Lamar, Missouri',
  '/birthplace?id=Dwight+D.+Eisenhower': 'Denison, Texas',
  '/birthplace?id=John+F.+Kennedy': 'Brookline, Massachusetts',
  '/birthplace?id=Lyndon+B.+Johnson': 'Stonewall, Texas',
  '/birthplace?id=Richard+Nixon': 'Yorba Linda, California',

  '/facts?id=George+Washington': {
    birthplace: 'Westmoreland County, Virginia',
    funFact:
      'George Washington is the only president whom the electors chose unanimously.',
  },
  '/facts?id=John+Adams': {
    birthplace: 'Braintree, Massachusetts',
    funFact: 'John Adams was the first president to live in the White House.',
  },
  '/facts?id=Thomas+Jefferson': {
    birthplace: 'Shadwell, Virginia',
    funFact:
      'Thomas Jefferson wrote his own epitaph, and it does not mention that he was president.',
  },
  '/facts?id=James+Madison': {
    birthplace: 'Port Conway, Virginia',
    funFact:
      'James Madison, at five feet four inches, was the shortest president.',
  },
  '/facts?id=James+Monroe': {
    birthplace: 'Westmoreland County, Virginia',
    funFact: 'James Monroe was the third president to die on Independence Day.',
  },
  '/facts?id=John+Quincy+Adams': {
    birthplace: 'Braintree, Massachusetts',
    funFact:
      'John Quincy Adams was the first president whose father had also been president.',
  },
  '/facts?id=Andrew+Jackson': {
    birthplace: 'the Waxhaws, on the border of the Carolinas',
    funFact: 'Andrew Jackson killed Charles Dickinson in a duel in 1806.',
  },
  '/facts?id=Martin+Van+Buren': {
    birthplace: 'Kinderhook, New York',
    funFact:
      'Martin Van Buren is the only president whose first language was not English. He grew up speaking Dutch.',
  },
  '/facts?id=William+Henry+Harrison': {
    birthplace: 'Charles City County, Virginia',
    funFact:
      'William Henry Harrison died after 31 days in office, the shortest presidency.',
  },
  '/facts?id=John+Tyler': {
    birthplace: 'Charles City County, Virginia',
    funFact: 'John Tyler had 15 children, more than any other president.',
  },
  '/facts?id=James+K.+Polk': {
    birthplace: 'Pineville, North Carolina',
    funFact:
      'James K. Polk promised to serve only one term, and he kept the promise.',
  },
  '/facts?id=Zachary+Taylor': {
    birthplace: 'Orange County, Virginia',
    funFact:
      'Zachary Taylor had never voted before 1848, the year he was elected president.',
  },
  '/facts?id=Millard+Fillmore': {
    birthplace: 'Cayuga County, New York',
    funFact:
      'Millard Fillmore was the last president who belonged to the Whig Party while in office.',
  },
  '/facts?id=Franklin+Pierce': {
    birthplace: 'Hillsborough, New Hampshire',
    funFact:
      'Franklin Pierce was the first president to deliver his inaugural address from memory.',
  },
  '/facts?id=James+Buchanan': {
    birthplace: 'Cove Gap, Pennsylvania',
    funFact: 'James Buchanan is the only president who never married.',
  },
  '/facts?id=Abraham+Lincoln': {
    birthplace: 'Hodgenville, Kentucky',
    funFact:
      'Abraham Lincoln is the only president who held a patent. It covered a device that floats riverboats over shallow water.',
  },
  '/facts?id=Andrew+Johnson': {
    birthplace: 'Raleigh, North Carolina',
    funFact: 'Andrew Johnson worked as a tailor before he entered politics.',
  },
  '/facts?id=Ulysses+S.+Grant': {
    birthplace: 'Point Pleasant, Ohio',
    funFact: 'Ulysses S. Grant was born Hiram Ulysses Grant.',
  },
  '/facts?id=Rutherford+B.+Hayes': {
    birthplace: 'Delaware, Ohio',
    funFact:
      'Rutherford B. Hayes was the first president to take the oath of office in the White House.',
  },
  '/facts?id=James+A.+Garfield': {
    birthplace: 'Moreland Hills, Ohio',
    funFact:
      'James A. Garfield published his own proof of the Pythagorean theorem in 1876.',
  },
  '/facts?id=Chester+A.+Arthur': {
    birthplace: 'Fairfield, Vermont',
    funFact:
      'Chester A. Arthur had the White House remodeled, with a fifty-foot glass screen by Louis Comfort Tiffany.',
  },
  '/facts?id=Grover+Cleveland': {
    birthplace: 'Caldwell, New Jersey',
    funFact:
      'Grover Cleveland married in the Blue Room of the White House in 1886, during his first term.',
  },
  '/facts?id=Benjamin+Harrison': {
    birthplace: 'North Bend, Ohio',
    funFact:
      'Benjamin Harrison brought electricity to the White House, but he and his wife feared the light switches.',
  },
  '/facts?id=William+McKinley': {
    birthplace: 'Niles, Ohio',
    funFact:
      'William McKinley campaigned in 1896 from his front porch in Canton, Ohio.',
  },
  '/facts?id=Theodore+Roosevelt': {
    birthplace: 'New York City',
    funFact:
      'Theodore Roosevelt won the 1906 Nobel Peace Prize for helping to end the Russo-Japanese War.',
  },
  '/facts?id=William+Howard+Taft': {
    birthplace: 'Cincinnati, Ohio',
    funFact:
      'William Howard Taft is the only person to have been both president and chief justice.',
  },
  '/facts?id=Woodrow+Wilson': {
    birthplace: 'Staunton, Virginia',
    funFact: 'Woodrow Wilson is the only president who earned a PhD.',
  },
  '/facts?id=Warren+G.+Harding': {
    birthplace: 'Blooming Grove, Ohio',
    funFact:
      'Warren G. Harding was the first sitting senator elected president.',
  },
  '/facts?id=Calvin+Coolidge': {
    birthplace: 'Plymouth Notch, Vermont',
    funFact: 'Calvin Coolidge is the only president born on Independence Day.',
  },
  '/facts?id=Herbert+Hoover': {
    birthplace: 'West Branch, Iowa',
    funFact:
      'Herbert Hoover developed gold mines in China before he entered politics.',
  },
  '/facts?id=Franklin+D.+Roosevelt': {
    birthplace: 'Hyde Park, New York',
    funFact:
      'Franklin D. Roosevelt is the only president who served more than two terms.',
  },
  '/facts?id=Harry+S.+Truman': {
    birthplace: 'Lamar, Missouri',
    funFact: 'The S in Harry S. Truman does not stand for any one name.',
  },
  '/facts?id=Dwight+D.+Eisenhower': {
    birthplace: 'Denison, Texas',
    funFact:
      'Dwight D. Eisenhower had golf balls painted black so that he could see them against snow.',
  },
  '/facts?id=John+F.+Kennedy': {
    birthplace: 'Brookline, Massachusetts',
    funFact:
      'John F. Kennedy, at 43, was the youngest person elected president.',
  },
  '/facts?id=Lyndon+B.+Johnson': {
    birthplace: 'Stonewall, Texas',
    funFact: 'Lyndon B. Johnson took the oath of office aboard Air Force One.',
  },
  '/facts?id=Richard+Nixon': {
    birthplace: 'Yorba Linda, California',
    funFact: 'Richard Nixon was the first president to visit Israel.',
  },
};
