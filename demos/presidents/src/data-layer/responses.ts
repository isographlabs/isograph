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
  id: 1,
  start: 1789,
  end: 1797,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      // The IDs of presidents start at 101, so none is also the ID of a term.
      id: 101,
      name: 'George Washington',
      portraitUrl: washingtonPortrait,
      portraitCredit: 'Painted by Gilbert Stuart in 1803',
      terms: [{ kind: 'TermRef.Id', value: 1 }],
    },
  },
};

const term2 = {
  id: 2,
  start: 1797,
  end: 1801,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 102,
      name: 'John Adams',
      portraitUrl: adamsPortrait,
      portraitCredit: 'Painted by Gilbert Stuart, about 1800 to 1815',
      terms: [{ kind: 'TermRef.Id', value: 2 }],
    },
  },
};

const term3 = {
  id: 3,
  start: 1801,
  end: 1809,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 103,
      name: 'Thomas Jefferson',
      portraitUrl: jeffersonPortrait,
      portraitCredit: 'Painted by Rembrandt Peale in 1800',
      terms: [{ kind: 'TermRef.Id', value: 3 }],
    },
  },
};

const term4 = {
  id: 4,
  start: 1809,
  end: 1817,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 104,
      name: 'James Madison',
      portraitUrl: madisonPortrait,
      portraitCredit: 'Painted by John Vanderlyn in 1816',
      terms: [{ kind: 'TermRef.Id', value: 4 }],
    },
  },
};

const term5 = {
  id: 5,
  start: 1817,
  end: 1825,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 105,
      name: 'James Monroe',
      portraitUrl: monroePortrait,
      portraitCredit: 'Painted by Samuel F. B. Morse, about 1819',
      terms: [{ kind: 'TermRef.Id', value: 5 }],
    },
  },
};

const term6 = {
  id: 6,
  start: 1825,
  end: 1829,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 106,
      name: 'John Quincy Adams',
      portraitUrl: quincyAdamsPortrait,
      portraitCredit: 'Painted by George P. A. Healy in 1858',
      terms: [{ kind: 'TermRef.Id', value: 6 }],
    },
  },
};

const term7 = {
  id: 7,
  start: 1829,
  end: 1837,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 107,
      name: 'Andrew Jackson',
      portraitUrl: jacksonPortrait,
      portraitCredit: 'Painted by Ralph E. W. Earl',
      terms: [{ kind: 'TermRef.Id', value: 7 }],
    },
  },
};

const term8 = {
  id: 8,
  start: 1837,
  end: 1841,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 108,
      name: 'Martin Van Buren',
      portraitUrl: vanBurenPortrait,
      portraitCredit: 'Painted by George P. A. Healy in 1858',
      terms: [{ kind: 'TermRef.Id', value: 8 }],
    },
  },
};

const term9 = {
  id: 9,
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
      id: 109,
      name: 'William Henry Harrison',
      portraitUrl: harrisonPortrait,
      portraitCredit: 'Painted by Albert Gallatin Hoit in 1840',
      terms: [{ kind: 'TermRef.Id', value: 9 }],
    },
  },
};

const term10 = {
  id: 10,
  start: 1841,
  end: 1845,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 110,
      name: 'John Tyler',
      portraitUrl: tylerPortrait,
      portraitCredit: 'Painted by George P. A. Healy in 1859',
      terms: [{ kind: 'TermRef.Id', value: 10 }],
    },
  },
};

const term11 = {
  id: 11,
  start: 1845,
  end: 1849,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 111,
      name: 'James K. Polk',
      portraitUrl: polkPortrait,
      portraitCredit:
        'Painted by George P. A. Healy in January and February 1846',
      terms: [{ kind: 'TermRef.Id', value: 11 }],
    },
  },
};

const term12 = {
  id: 12,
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
      id: 112,
      name: 'Zachary Taylor',
      portraitUrl: taylorPortrait,
      portraitCredit: 'Painted by Joseph Henry Bush in 1848',
      terms: [{ kind: 'TermRef.Id', value: 12 }],
    },
  },
};

const term13 = {
  id: 13,
  start: 1850,
  end: 1853,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 113,
      name: 'Millard Fillmore',
      portraitUrl: fillmorePortrait,
      portraitCredit: 'Painted by George P. A. Healy in 1857',
      terms: [{ kind: 'TermRef.Id', value: 13 }],
    },
  },
};

const term14 = {
  id: 14,
  start: 1853,
  end: 1857,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 114,
      name: 'Franklin Pierce',
      portraitUrl: piercePortrait,
      portraitCredit: 'Painted by George P. A. Healy in 1858',
      terms: [{ kind: 'TermRef.Id', value: 14 }],
    },
  },
};

const term15 = {
  id: 15,
  start: 1857,
  end: 1861,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 115,
      name: 'James Buchanan',
      portraitUrl: buchananPortrait,
      portraitCredit: 'Painted by George P. A. Healy in 1859',
      terms: [{ kind: 'TermRef.Id', value: 15 }],
    },
  },
};

const term16 = {
  id: 16,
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
      id: 116,
      name: 'Abraham Lincoln',
      portraitUrl: lincolnPortrait,
      portraitCredit: 'Painted by George P. A. Healy in 1869',
      terms: [{ kind: 'TermRef.Id', value: 16 }],
    },
  },
};

const term17 = {
  id: 17,
  start: 1865,
  end: 1869,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 117,
      name: 'Andrew Johnson',
      portraitUrl: johnsonPortrait,
      portraitCredit: 'Painted by Washington Bogart Cooper, after 1866',
      terms: [{ kind: 'TermRef.Id', value: 17 }],
    },
  },
};

const term18 = {
  id: 18,
  start: 1869,
  end: 1877,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 118,
      name: 'Ulysses S. Grant',
      portraitUrl: grantPortrait,
      portraitCredit: 'Painted by Thomas Le Clear, between 1875 and 1885',
      terms: [{ kind: 'TermRef.Id', value: 18 }],
    },
  },
};

const term19 = {
  id: 19,
  start: 1877,
  end: 1881,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 119,
      name: 'Rutherford B. Hayes',
      portraitUrl: hayesPortrait,
      portraitCredit: 'Painted by Daniel Huntington in 1884',
      terms: [{ kind: 'TermRef.Id', value: 19 }],
    },
  },
};

const term20 = {
  id: 20,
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
      id: 120,
      name: 'James A. Garfield',
      portraitUrl: garfieldPortrait,
      portraitCredit: 'Painted by Calvin Curtis in 1881',
      terms: [{ kind: 'TermRef.Id', value: 20 }],
    },
  },
};

const term21 = {
  id: 21,
  start: 1881,
  end: 1885,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 121,
      name: 'Chester A. Arthur',
      portraitUrl: arthurPortrait,
      portraitCredit: 'Painted by Daniel Huntington in 1885',
      terms: [{ kind: 'TermRef.Id', value: 21 }],
    },
  },
};

const term22 = {
  id: 22,
  start: 1885,
  end: 1889,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 122,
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
  id: 23,
  start: 1889,
  end: 1893,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 123,
      name: 'Benjamin Harrison',
      portraitUrl: benjaminHarrisonPortrait,
      portraitCredit: 'Painted by Eastman Johnson in 1895',
      terms: [{ kind: 'TermRef.Id', value: 23 }],
    },
  },
};

const term24 = {
  id: 24,
  start: 1893,
  end: 1897,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 122,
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
  id: 25,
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
      id: 124,
      name: 'William McKinley',
      portraitUrl: mckinleyPortrait,
      portraitCredit: 'Painted by Harriet Anderson Stubbs Murphy in 1902',
      terms: [{ kind: 'TermRef.Id', value: 25 }],
    },
  },
};

const term26 = {
  id: 26,
  start: 1901,
  end: 1909,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 125,
      name: 'Theodore Roosevelt',
      portraitUrl: rooseveltPortrait,
      portraitCredit: 'Painted by John Singer Sargent in 1903',
      terms: [{ kind: 'TermRef.Id', value: 26 }],
    },
  },
};

const term27 = {
  id: 27,
  start: 1909,
  end: 1913,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 126,
      name: 'William Howard Taft',
      portraitUrl: taftPortrait,
      portraitCredit: 'Painted by Anders Zorn in 1911',
      terms: [{ kind: 'TermRef.Id', value: 27 }],
    },
  },
};

const term28 = {
  id: 28,
  start: 1913,
  end: 1921,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 127,
      name: 'Woodrow Wilson',
      portraitUrl: wilsonPortrait,
      portraitCredit: 'Painted by Frank Graham Cootes in 1913',
      terms: [{ kind: 'TermRef.Id', value: 28 }],
    },
  },
};

const term29 = {
  id: 29,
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
      id: 128,
      name: 'Warren G. Harding',
      portraitUrl: hardingPortrait,
      portraitCredit: 'Painted by Edmund Hodgson Smart in June 1922',
      terms: [{ kind: 'TermRef.Id', value: 29 }],
    },
  },
};

const term30 = {
  id: 30,
  start: 1923,
  end: 1929,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 129,
      name: 'Calvin Coolidge',
      portraitUrl: coolidgePortrait,
      portraitCredit: 'Painted by Philip de László in 1926',
      terms: [{ kind: 'TermRef.Id', value: 30 }],
    },
  },
};

const term31 = {
  id: 31,
  start: 1929,
  end: 1933,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 130,
      name: 'Herbert Hoover',
      portraitUrl: hooverPortrait,
      portraitCredit: 'Painted by Edmund Charles Tarbell in 1921',
      terms: [{ kind: 'TermRef.Id', value: 31 }],
    },
  },
};

const term32 = {
  id: 32,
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
      id: 131,
      name: 'Franklin D. Roosevelt',
      portraitUrl: franklinRooseveltPortrait,
      portraitCredit: 'Painted by Douglas Chandor in 1945',
      terms: [{ kind: 'TermRef.Id', value: 32 }],
    },
  },
};

const term33 = {
  id: 33,
  start: 1945,
  end: 1953,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 132,
      name: 'Harry S. Truman',
      portraitUrl: trumanPortrait,
      portraitCredit: 'Painted by Greta Kempton in 1947',
      terms: [{ kind: 'TermRef.Id', value: 33 }],
    },
  },
};

const term34 = {
  id: 34,
  start: 1953,
  end: 1961,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 133,
      name: 'Dwight D. Eisenhower',
      portraitUrl: eisenhowerPortrait,
      portraitCredit: 'Painted by Thomas Edgar Stephens in 1947',
      terms: [{ kind: 'TermRef.Id', value: 34 }],
    },
  },
};

const term35 = {
  id: 35,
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
      id: 134,
      name: 'John F. Kennedy',
      portraitUrl: kennedyPortrait,
      portraitCredit: 'Painted by Aaron Shikler in 1970',
      terms: [{ kind: 'TermRef.Id', value: 35 }],
    },
  },
};

const term36 = {
  id: 36,
  start: 1963,
  end: 1969,
  termEnd: { kind: 'TermEnd.Completed', value: null },
  president: {
    kind: 'PresidentRef.Record',
    value: {
      id: 135,
      name: 'Lyndon B. Johnson',
      portraitUrl: lyndonJohnsonPortrait,
      portraitCredit: 'Painted by Elizabeth Shoumatoff in 1968',
      terms: [{ kind: 'TermRef.Id', value: 36 }],
    },
  },
};

const term37 = {
  id: 37,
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
      id: 136,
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
  id: 101,
  name: 'George Washington',
  portraitUrl: washingtonPortrait,
  portraitCredit: 'Painted by Gilbert Stuart in 1803',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 1,
        start: 1789,
        end: 1797,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 101 },
      },
    },
  ],
};

const adams = {
  id: 102,
  name: 'John Adams',
  portraitUrl: adamsPortrait,
  portraitCredit: 'Painted by Gilbert Stuart, about 1800 to 1815',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 2,
        start: 1797,
        end: 1801,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 102 },
      },
    },
  ],
};

const jefferson = {
  id: 103,
  name: 'Thomas Jefferson',
  portraitUrl: jeffersonPortrait,
  portraitCredit: 'Painted by Rembrandt Peale in 1800',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 3,
        start: 1801,
        end: 1809,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 103 },
      },
    },
  ],
};

const madison = {
  id: 104,
  name: 'James Madison',
  portraitUrl: madisonPortrait,
  portraitCredit: 'Painted by John Vanderlyn in 1816',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 4,
        start: 1809,
        end: 1817,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 104 },
      },
    },
  ],
};

const monroe = {
  id: 105,
  name: 'James Monroe',
  portraitUrl: monroePortrait,
  portraitCredit: 'Painted by Samuel F. B. Morse, about 1819',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 5,
        start: 1817,
        end: 1825,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 105 },
      },
    },
  ],
};

const quincyAdams = {
  id: 106,
  name: 'John Quincy Adams',
  portraitUrl: quincyAdamsPortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1858',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 6,
        start: 1825,
        end: 1829,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 106 },
      },
    },
  ],
};

const jackson = {
  id: 107,
  name: 'Andrew Jackson',
  portraitUrl: jacksonPortrait,
  portraitCredit: 'Painted by Ralph E. W. Earl',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 7,
        start: 1829,
        end: 1837,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 107 },
      },
    },
  ],
};

const vanBuren = {
  id: 108,
  name: 'Martin Van Buren',
  portraitUrl: vanBurenPortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1858',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 8,
        start: 1837,
        end: 1841,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 108 },
      },
    },
  ],
};

const harrison = {
  id: 109,
  name: 'William Henry Harrison',
  portraitUrl: harrisonPortrait,
  portraitCredit: 'Painted by Albert Gallatin Hoit in 1840',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 9,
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
        president: { kind: 'PresidentRef.Id', value: 109 },
      },
    },
  ],
};

const tyler = {
  id: 110,
  name: 'John Tyler',
  portraitUrl: tylerPortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1859',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 10,
        start: 1841,
        end: 1845,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 110 },
      },
    },
  ],
};

const polk = {
  id: 111,
  name: 'James K. Polk',
  portraitUrl: polkPortrait,
  portraitCredit: 'Painted by George P. A. Healy in January and February 1846',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 11,
        start: 1845,
        end: 1849,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 111 },
      },
    },
  ],
};

const taylor = {
  id: 112,
  name: 'Zachary Taylor',
  portraitUrl: taylorPortrait,
  portraitCredit: 'Painted by Joseph Henry Bush in 1848',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 12,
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
        president: { kind: 'PresidentRef.Id', value: 112 },
      },
    },
  ],
};

const fillmore = {
  id: 113,
  name: 'Millard Fillmore',
  portraitUrl: fillmorePortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1857',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 13,
        start: 1850,
        end: 1853,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 113 },
      },
    },
  ],
};

const pierce = {
  id: 114,
  name: 'Franklin Pierce',
  portraitUrl: piercePortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1858',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 14,
        start: 1853,
        end: 1857,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 114 },
      },
    },
  ],
};

const buchanan = {
  id: 115,
  name: 'James Buchanan',
  portraitUrl: buchananPortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1859',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 15,
        start: 1857,
        end: 1861,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 115 },
      },
    },
  ],
};

const lincoln = {
  id: 116,
  name: 'Abraham Lincoln',
  portraitUrl: lincolnPortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1869',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 16,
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
        president: { kind: 'PresidentRef.Id', value: 116 },
      },
    },
  ],
};

const johnson = {
  id: 117,
  name: 'Andrew Johnson',
  portraitUrl: johnsonPortrait,
  portraitCredit: 'Painted by Washington Bogart Cooper, after 1866',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 17,
        start: 1865,
        end: 1869,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 117 },
      },
    },
  ],
};

const grant = {
  id: 118,
  name: 'Ulysses S. Grant',
  portraitUrl: grantPortrait,
  portraitCredit: 'Painted by Thomas Le Clear, between 1875 and 1885',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 18,
        start: 1869,
        end: 1877,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 118 },
      },
    },
  ],
};

const hayes = {
  id: 119,
  name: 'Rutherford B. Hayes',
  portraitUrl: hayesPortrait,
  portraitCredit: 'Painted by Daniel Huntington in 1884',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 19,
        start: 1877,
        end: 1881,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 119 },
      },
    },
  ],
};

const garfield = {
  id: 120,
  name: 'James A. Garfield',
  portraitUrl: garfieldPortrait,
  portraitCredit: 'Painted by Calvin Curtis in 1881',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 20,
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
        president: { kind: 'PresidentRef.Id', value: 120 },
      },
    },
  ],
};

const arthur = {
  id: 121,
  name: 'Chester A. Arthur',
  portraitUrl: arthurPortrait,
  portraitCredit: 'Painted by Daniel Huntington in 1885',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 21,
        start: 1881,
        end: 1885,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 121 },
      },
    },
  ],
};

const cleveland = {
  id: 122,
  name: 'Grover Cleveland',
  portraitUrl: clevelandPortrait,
  portraitCredit: 'Painted by Eastman Johnson in 1884',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 22,
        start: 1885,
        end: 1889,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 122 },
      },
    },
    {
      kind: 'TermRef.Record',
      value: {
        id: 24,
        start: 1893,
        end: 1897,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 122 },
      },
    },
  ],
};

const benjaminHarrison = {
  id: 123,
  name: 'Benjamin Harrison',
  portraitUrl: benjaminHarrisonPortrait,
  portraitCredit: 'Painted by Eastman Johnson in 1895',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 23,
        start: 1889,
        end: 1893,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 123 },
      },
    },
  ],
};

const mckinley = {
  id: 124,
  name: 'William McKinley',
  portraitUrl: mckinleyPortrait,
  portraitCredit: 'Painted by Harriet Anderson Stubbs Murphy in 1902',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 25,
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
        president: { kind: 'PresidentRef.Id', value: 124 },
      },
    },
  ],
};

const roosevelt = {
  id: 125,
  name: 'Theodore Roosevelt',
  portraitUrl: rooseveltPortrait,
  portraitCredit: 'Painted by John Singer Sargent in 1903',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 26,
        start: 1901,
        end: 1909,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 125 },
      },
    },
  ],
};

const taft = {
  id: 126,
  name: 'William Howard Taft',
  portraitUrl: taftPortrait,
  portraitCredit: 'Painted by Anders Zorn in 1911',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 27,
        start: 1909,
        end: 1913,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 126 },
      },
    },
  ],
};

const wilson = {
  id: 127,
  name: 'Woodrow Wilson',
  portraitUrl: wilsonPortrait,
  portraitCredit: 'Painted by Frank Graham Cootes in 1913',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 28,
        start: 1913,
        end: 1921,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 127 },
      },
    },
  ],
};

const harding = {
  id: 128,
  name: 'Warren G. Harding',
  portraitUrl: hardingPortrait,
  portraitCredit: 'Painted by Edmund Hodgson Smart in June 1922',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 29,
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
        president: { kind: 'PresidentRef.Id', value: 128 },
      },
    },
  ],
};

const coolidge = {
  id: 129,
  name: 'Calvin Coolidge',
  portraitUrl: coolidgePortrait,
  portraitCredit: 'Painted by Philip de László in 1926',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 30,
        start: 1923,
        end: 1929,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 129 },
      },
    },
  ],
};

const hoover = {
  id: 130,
  name: 'Herbert Hoover',
  portraitUrl: hooverPortrait,
  portraitCredit: 'Painted by Edmund Charles Tarbell in 1921',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 31,
        start: 1929,
        end: 1933,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 130 },
      },
    },
  ],
};

const franklinRoosevelt = {
  id: 131,
  name: 'Franklin D. Roosevelt',
  portraitUrl: franklinRooseveltPortrait,
  portraitCredit: 'Painted by Douglas Chandor in 1945',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 32,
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
        president: { kind: 'PresidentRef.Id', value: 131 },
      },
    },
  ],
};

const truman = {
  id: 132,
  name: 'Harry S. Truman',
  portraitUrl: trumanPortrait,
  portraitCredit: 'Painted by Greta Kempton in 1947',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 33,
        start: 1945,
        end: 1953,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 132 },
      },
    },
  ],
};

const eisenhower = {
  id: 133,
  name: 'Dwight D. Eisenhower',
  portraitUrl: eisenhowerPortrait,
  portraitCredit: 'Painted by Thomas Edgar Stephens in 1947',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 34,
        start: 1953,
        end: 1961,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 133 },
      },
    },
  ],
};

const kennedy = {
  id: 134,
  name: 'John F. Kennedy',
  portraitUrl: kennedyPortrait,
  portraitCredit: 'Painted by Aaron Shikler in 1970',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 35,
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
        president: { kind: 'PresidentRef.Id', value: 134 },
      },
    },
  ],
};

const lyndonJohnson = {
  id: 135,
  name: 'Lyndon B. Johnson',
  portraitUrl: lyndonJohnsonPortrait,
  portraitCredit: 'Painted by Elizabeth Shoumatoff in 1968',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 36,
        start: 1963,
        end: 1969,
        termEnd: { kind: 'TermEnd.Completed', value: null },
        president: { kind: 'PresidentRef.Id', value: 135 },
      },
    },
  ],
};

const nixon = {
  id: 136,
  name: 'Richard Nixon',
  portraitUrl: nixonPortrait,
  portraitCredit: 'Painted by James Anthony Wills in 1984',
  terms: [
    {
      kind: 'TermRef.Record',
      value: {
        id: 37,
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
        president: { kind: 'PresidentRef.Id', value: 136 },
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
  '/presidents/101': washington,
  '/presidents/102': adams,
  '/presidents/103': jefferson,
  '/presidents/104': madison,
  '/presidents/105': monroe,
  '/presidents/106': quincyAdams,
  '/presidents/107': jackson,
  '/presidents/108': vanBuren,
  '/presidents/109': harrison,
  '/presidents/110': tyler,
  '/presidents/111': polk,
  '/presidents/112': taylor,
  '/presidents/113': fillmore,
  '/presidents/114': pierce,
  '/presidents/115': buchanan,
  '/presidents/116': lincoln,
  '/presidents/117': johnson,
  '/presidents/118': grant,
  '/presidents/119': hayes,
  '/presidents/120': garfield,
  '/presidents/121': arthur,
  '/presidents/122': cleveland,
  '/presidents/123': benjaminHarrison,
  '/presidents/124': mckinley,
  '/presidents/125': roosevelt,
  '/presidents/126': taft,
  '/presidents/127': wilson,
  '/presidents/128': harding,
  '/presidents/129': coolidge,
  '/presidents/130': hoover,
  '/presidents/131': franklinRoosevelt,
  '/presidents/132': truman,
  '/presidents/133': eisenhower,
  '/presidents/134': kennedy,
  '/presidents/135': lyndonJohnson,
  '/presidents/136': nixon,

  '/fun-fact?id=101':
    'George Washington is the only president whom the electors chose unanimously.',
  '/fun-fact?id=102':
    'John Adams was the first president to live in the White House.',
  '/fun-fact?id=103':
    'Thomas Jefferson wrote his own epitaph, and it does not mention that he was president.',
  '/fun-fact?id=104':
    'James Madison, at five feet four inches, was the shortest president.',
  '/fun-fact?id=105':
    'James Monroe was the third president to die on Independence Day.',
  '/fun-fact?id=106':
    'John Quincy Adams was the first president whose father had also been president.',
  '/fun-fact?id=107':
    'Andrew Jackson killed Charles Dickinson in a duel in 1806.',
  '/fun-fact?id=108':
    'Martin Van Buren is the only president whose first language was not English. He grew up speaking Dutch.',
  '/fun-fact?id=109':
    'William Henry Harrison died after 31 days in office, the shortest presidency.',
  '/fun-fact?id=110':
    'John Tyler had 15 children, more than any other president.',
  '/fun-fact?id=111':
    'James K. Polk promised to serve only one term, and he kept the promise.',
  '/fun-fact?id=112':
    'Zachary Taylor had never voted before 1848, the year he was elected president.',
  '/fun-fact?id=113':
    'Millard Fillmore was the last president who belonged to the Whig Party while in office.',
  '/fun-fact?id=114':
    'Franklin Pierce was the first president to deliver his inaugural address from memory.',
  '/fun-fact?id=115': 'James Buchanan is the only president who never married.',
  '/fun-fact?id=116':
    'Abraham Lincoln is the only president who held a patent. It covered a device that floats riverboats over shallow water.',
  '/fun-fact?id=117':
    'Andrew Johnson worked as a tailor before he entered politics.',
  '/fun-fact?id=118': 'Ulysses S. Grant was born Hiram Ulysses Grant.',
  '/fun-fact?id=119':
    'Rutherford B. Hayes was the first president to take the oath of office in the White House.',
  '/fun-fact?id=120':
    'James A. Garfield published his own proof of the Pythagorean theorem in 1876.',
  '/fun-fact?id=121':
    'Chester A. Arthur had the White House remodeled, with a fifty-foot glass screen by Louis Comfort Tiffany.',
  '/fun-fact?id=122':
    'Grover Cleveland married in the Blue Room of the White House in 1886, during his first term.',
  '/fun-fact?id=123':
    'Benjamin Harrison brought electricity to the White House, but he and his wife feared the light switches.',
  '/fun-fact?id=124':
    'William McKinley campaigned in 1896 from his front porch in Canton, Ohio.',
  '/fun-fact?id=125':
    'Theodore Roosevelt won the 1906 Nobel Peace Prize for helping to end the Russo-Japanese War.',
  '/fun-fact?id=126':
    'William Howard Taft is the only person to have been both president and chief justice.',
  '/fun-fact?id=127': 'Woodrow Wilson is the only president who earned a PhD.',
  '/fun-fact?id=128':
    'Warren G. Harding was the first sitting senator elected president.',
  '/fun-fact?id=129':
    'Calvin Coolidge is the only president born on Independence Day.',
  '/fun-fact?id=130':
    'Herbert Hoover developed gold mines in China before he entered politics.',
  '/fun-fact?id=131':
    'Franklin D. Roosevelt is the only president who served more than two terms.',
  '/fun-fact?id=132':
    'The S in Harry S. Truman does not stand for any one name.',
  '/fun-fact?id=133':
    'Dwight D. Eisenhower had golf balls painted black so that he could see them against snow.',
  '/fun-fact?id=134':
    'John F. Kennedy, at 43, was the youngest person elected president.',
  '/fun-fact?id=135':
    'Lyndon B. Johnson took the oath of office aboard Air Force One.',
  '/fun-fact?id=136': 'Richard Nixon was the first president to visit Israel.',

  '/birthplace?id=101': 'Westmoreland County, Virginia',
  '/birthplace?id=102': 'Braintree, Massachusetts',
  '/birthplace?id=103': 'Shadwell, Virginia',
  '/birthplace?id=104': 'Port Conway, Virginia',
  '/birthplace?id=105': 'Westmoreland County, Virginia',
  '/birthplace?id=106': 'Braintree, Massachusetts',
  '/birthplace?id=107': 'the Waxhaws, on the border of the Carolinas',
  '/birthplace?id=108': 'Kinderhook, New York',
  '/birthplace?id=109': 'Charles City County, Virginia',
  '/birthplace?id=110': 'Charles City County, Virginia',
  '/birthplace?id=111': 'Pineville, North Carolina',
  '/birthplace?id=112': 'Orange County, Virginia',
  '/birthplace?id=113': 'Cayuga County, New York',
  '/birthplace?id=114': 'Hillsborough, New Hampshire',
  '/birthplace?id=115': 'Cove Gap, Pennsylvania',
  '/birthplace?id=116': 'Hodgenville, Kentucky',
  '/birthplace?id=117': 'Raleigh, North Carolina',
  '/birthplace?id=118': 'Point Pleasant, Ohio',
  '/birthplace?id=119': 'Delaware, Ohio',
  '/birthplace?id=120': 'Moreland Hills, Ohio',
  '/birthplace?id=121': 'Fairfield, Vermont',
  '/birthplace?id=122': 'Caldwell, New Jersey',
  '/birthplace?id=123': 'North Bend, Ohio',
  '/birthplace?id=124': 'Niles, Ohio',
  '/birthplace?id=125': 'New York City',
  '/birthplace?id=126': 'Cincinnati, Ohio',
  '/birthplace?id=127': 'Staunton, Virginia',
  '/birthplace?id=128': 'Blooming Grove, Ohio',
  '/birthplace?id=129': 'Plymouth Notch, Vermont',
  '/birthplace?id=130': 'West Branch, Iowa',
  '/birthplace?id=131': 'Hyde Park, New York',
  '/birthplace?id=132': 'Lamar, Missouri',
  '/birthplace?id=133': 'Denison, Texas',
  '/birthplace?id=134': 'Brookline, Massachusetts',
  '/birthplace?id=135': 'Stonewall, Texas',
  '/birthplace?id=136': 'Yorba Linda, California',

  '/facts?id=101': {
    birthplace: 'Westmoreland County, Virginia',
    funFact:
      'George Washington is the only president whom the electors chose unanimously.',
  },
  '/facts?id=102': {
    birthplace: 'Braintree, Massachusetts',
    funFact: 'John Adams was the first president to live in the White House.',
  },
  '/facts?id=103': {
    birthplace: 'Shadwell, Virginia',
    funFact:
      'Thomas Jefferson wrote his own epitaph, and it does not mention that he was president.',
  },
  '/facts?id=104': {
    birthplace: 'Port Conway, Virginia',
    funFact:
      'James Madison, at five feet four inches, was the shortest president.',
  },
  '/facts?id=105': {
    birthplace: 'Westmoreland County, Virginia',
    funFact: 'James Monroe was the third president to die on Independence Day.',
  },
  '/facts?id=106': {
    birthplace: 'Braintree, Massachusetts',
    funFact:
      'John Quincy Adams was the first president whose father had also been president.',
  },
  '/facts?id=107': {
    birthplace: 'the Waxhaws, on the border of the Carolinas',
    funFact: 'Andrew Jackson killed Charles Dickinson in a duel in 1806.',
  },
  '/facts?id=108': {
    birthplace: 'Kinderhook, New York',
    funFact:
      'Martin Van Buren is the only president whose first language was not English. He grew up speaking Dutch.',
  },
  '/facts?id=109': {
    birthplace: 'Charles City County, Virginia',
    funFact:
      'William Henry Harrison died after 31 days in office, the shortest presidency.',
  },
  '/facts?id=110': {
    birthplace: 'Charles City County, Virginia',
    funFact: 'John Tyler had 15 children, more than any other president.',
  },
  '/facts?id=111': {
    birthplace: 'Pineville, North Carolina',
    funFact:
      'James K. Polk promised to serve only one term, and he kept the promise.',
  },
  '/facts?id=112': {
    birthplace: 'Orange County, Virginia',
    funFact:
      'Zachary Taylor had never voted before 1848, the year he was elected president.',
  },
  '/facts?id=113': {
    birthplace: 'Cayuga County, New York',
    funFact:
      'Millard Fillmore was the last president who belonged to the Whig Party while in office.',
  },
  '/facts?id=114': {
    birthplace: 'Hillsborough, New Hampshire',
    funFact:
      'Franklin Pierce was the first president to deliver his inaugural address from memory.',
  },
  '/facts?id=115': {
    birthplace: 'Cove Gap, Pennsylvania',
    funFact: 'James Buchanan is the only president who never married.',
  },
  '/facts?id=116': {
    birthplace: 'Hodgenville, Kentucky',
    funFact:
      'Abraham Lincoln is the only president who held a patent. It covered a device that floats riverboats over shallow water.',
  },
  '/facts?id=117': {
    birthplace: 'Raleigh, North Carolina',
    funFact: 'Andrew Johnson worked as a tailor before he entered politics.',
  },
  '/facts?id=118': {
    birthplace: 'Point Pleasant, Ohio',
    funFact: 'Ulysses S. Grant was born Hiram Ulysses Grant.',
  },
  '/facts?id=119': {
    birthplace: 'Delaware, Ohio',
    funFact:
      'Rutherford B. Hayes was the first president to take the oath of office in the White House.',
  },
  '/facts?id=120': {
    birthplace: 'Moreland Hills, Ohio',
    funFact:
      'James A. Garfield published his own proof of the Pythagorean theorem in 1876.',
  },
  '/facts?id=121': {
    birthplace: 'Fairfield, Vermont',
    funFact:
      'Chester A. Arthur had the White House remodeled, with a fifty-foot glass screen by Louis Comfort Tiffany.',
  },
  '/facts?id=122': {
    birthplace: 'Caldwell, New Jersey',
    funFact:
      'Grover Cleveland married in the Blue Room of the White House in 1886, during his first term.',
  },
  '/facts?id=123': {
    birthplace: 'North Bend, Ohio',
    funFact:
      'Benjamin Harrison brought electricity to the White House, but he and his wife feared the light switches.',
  },
  '/facts?id=124': {
    birthplace: 'Niles, Ohio',
    funFact:
      'William McKinley campaigned in 1896 from his front porch in Canton, Ohio.',
  },
  '/facts?id=125': {
    birthplace: 'New York City',
    funFact:
      'Theodore Roosevelt won the 1906 Nobel Peace Prize for helping to end the Russo-Japanese War.',
  },
  '/facts?id=126': {
    birthplace: 'Cincinnati, Ohio',
    funFact:
      'William Howard Taft is the only person to have been both president and chief justice.',
  },
  '/facts?id=127': {
    birthplace: 'Staunton, Virginia',
    funFact: 'Woodrow Wilson is the only president who earned a PhD.',
  },
  '/facts?id=128': {
    birthplace: 'Blooming Grove, Ohio',
    funFact:
      'Warren G. Harding was the first sitting senator elected president.',
  },
  '/facts?id=129': {
    birthplace: 'Plymouth Notch, Vermont',
    funFact: 'Calvin Coolidge is the only president born on Independence Day.',
  },
  '/facts?id=130': {
    birthplace: 'West Branch, Iowa',
    funFact:
      'Herbert Hoover developed gold mines in China before he entered politics.',
  },
  '/facts?id=131': {
    birthplace: 'Hyde Park, New York',
    funFact:
      'Franklin D. Roosevelt is the only president who served more than two terms.',
  },
  '/facts?id=132': {
    birthplace: 'Lamar, Missouri',
    funFact: 'The S in Harry S. Truman does not stand for any one name.',
  },
  '/facts?id=133': {
    birthplace: 'Denison, Texas',
    funFact:
      'Dwight D. Eisenhower had golf balls painted black so that he could see them against snow.',
  },
  '/facts?id=134': {
    birthplace: 'Brookline, Massachusetts',
    funFact:
      'John F. Kennedy, at 43, was the youngest person elected president.',
  },
  '/facts?id=135': {
    birthplace: 'Stonewall, Texas',
    funFact: 'Lyndon B. Johnson took the oath of office aboard Air Force One.',
  },
  '/facts?id=136': {
    birthplace: 'Yorba Linda, California',
    funFact: 'Richard Nixon was the first president to visit Israel.',
  },
};
