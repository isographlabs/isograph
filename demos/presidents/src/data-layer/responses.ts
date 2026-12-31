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

const variant = (kind: string) => (value: unknown) => ({ kind, value });

export const none = variant('Option.None')(null);
export const some = variant('Option.Some');

const presidentId = variant('PresidentRef.Id');
const presidentRecord = variant('PresidentRef.Record');

const termId = variant('TermRef.Id');
const termRecord = variant('TermRef.Record');

const completed = variant('TermEnd.Completed')(null);
const diedInOffice = variant('TermEnd.DiedInOffice');
const resigned = variant('TermEnd.Resigned');

const assassination = variant('DeathReason.Assassination');
const medical = variant('DeathReason.Medical');

const term1 = {
  id: 1,
  start: 1789,
  end: 1797,
  termEnd: completed,
  president: presidentRecord({
    // The IDs of presidents start at 101, so none is also the ID of a term.
    id: 101,
    name: 'George Washington',
    portraitUrl: washingtonPortrait,
    portraitCredit: 'Painted by Gilbert Stuart in 1803',
    terms: [termId(1)],
  }),
};

const term2 = {
  id: 2,
  start: 1797,
  end: 1801,
  termEnd: completed,
  president: presidentRecord({
    id: 102,
    name: 'John Adams',
    portraitUrl: adamsPortrait,
    portraitCredit: 'Painted by Gilbert Stuart, about 1800 to 1815',
    terms: [termId(2)],
  }),
};

const term3 = {
  id: 3,
  start: 1801,
  end: 1809,
  termEnd: completed,
  president: presidentRecord({
    id: 103,
    name: 'Thomas Jefferson',
    portraitUrl: jeffersonPortrait,
    portraitCredit: 'Painted by Rembrandt Peale in 1800',
    terms: [termId(3)],
  }),
};

const term4 = {
  id: 4,
  start: 1809,
  end: 1817,
  termEnd: completed,
  president: presidentRecord({
    id: 104,
    name: 'James Madison',
    portraitUrl: madisonPortrait,
    portraitCredit: 'Painted by John Vanderlyn in 1816',
    terms: [termId(4)],
  }),
};

const term5 = {
  id: 5,
  start: 1817,
  end: 1825,
  termEnd: completed,
  president: presidentRecord({
    id: 105,
    name: 'James Monroe',
    portraitUrl: monroePortrait,
    portraitCredit: 'Painted by Samuel F. B. Morse, about 1819',
    terms: [termId(5)],
  }),
};

const term6 = {
  id: 6,
  start: 1825,
  end: 1829,
  termEnd: completed,
  president: presidentRecord({
    id: 106,
    name: 'John Quincy Adams',
    portraitUrl: quincyAdamsPortrait,
    portraitCredit: 'Painted by George P. A. Healy in 1858',
    terms: [termId(6)],
  }),
};

const term7 = {
  id: 7,
  start: 1829,
  end: 1837,
  termEnd: completed,
  president: presidentRecord({
    id: 107,
    name: 'Andrew Jackson',
    portraitUrl: jacksonPortrait,
    portraitCredit: 'Painted by Ralph E. W. Earl',
    terms: [termId(7)],
  }),
};

const term8 = {
  id: 8,
  start: 1837,
  end: 1841,
  termEnd: completed,
  president: presidentRecord({
    id: 108,
    name: 'Martin Van Buren',
    portraitUrl: vanBurenPortrait,
    portraitCredit: 'Painted by George P. A. Healy in 1858',
    terms: [termId(8)],
  }),
};

const term9 = {
  id: 9,
  start: 1841,
  end: 1841,
  termEnd: diedInOffice({
    date: 'April 4, 1841',
    successorName: 'John Tyler',
    reason: medical({ reason: 'His doctors diagnosed pneumonia' }),
  }),
  president: presidentRecord({
    id: 109,
    name: 'William Henry Harrison',
    portraitUrl: harrisonPortrait,
    portraitCredit: 'Painted by Albert Gallatin Hoit in 1840',
    terms: [termId(9)],
  }),
};

const term10 = {
  id: 10,
  start: 1841,
  end: 1845,
  termEnd: completed,
  president: presidentRecord({
    id: 110,
    name: 'John Tyler',
    portraitUrl: tylerPortrait,
    portraitCredit: 'Painted by George P. A. Healy in 1859',
    terms: [termId(10)],
  }),
};

const term11 = {
  id: 11,
  start: 1845,
  end: 1849,
  termEnd: completed,
  president: presidentRecord({
    id: 111,
    name: 'James K. Polk',
    portraitUrl: polkPortrait,
    portraitCredit:
      'Painted by George P. A. Healy in January and February 1846',
    terms: [termId(11)],
  }),
};

const term12 = {
  id: 12,
  start: 1849,
  end: 1850,
  termEnd: diedInOffice({
    date: 'July 9, 1850',
    successorName: 'Millard Fillmore',
    reason: medical({ reason: 'His doctors diagnosed acute gastroenteritis' }),
  }),
  president: presidentRecord({
    id: 112,
    name: 'Zachary Taylor',
    portraitUrl: taylorPortrait,
    portraitCredit: 'Painted by Joseph Henry Bush in 1848',
    terms: [termId(12)],
  }),
};

const term13 = {
  id: 13,
  start: 1850,
  end: 1853,
  termEnd: completed,
  president: presidentRecord({
    id: 113,
    name: 'Millard Fillmore',
    portraitUrl: fillmorePortrait,
    portraitCredit: 'Painted by George P. A. Healy in 1857',
    terms: [termId(13)],
  }),
};

const term14 = {
  id: 14,
  start: 1853,
  end: 1857,
  termEnd: completed,
  president: presidentRecord({
    id: 114,
    name: 'Franklin Pierce',
    portraitUrl: piercePortrait,
    portraitCredit: 'Painted by George P. A. Healy in 1858',
    terms: [termId(14)],
  }),
};

const term15 = {
  id: 15,
  start: 1857,
  end: 1861,
  termEnd: completed,
  president: presidentRecord({
    id: 115,
    name: 'James Buchanan',
    portraitUrl: buchananPortrait,
    portraitCredit: 'Painted by George P. A. Healy in 1859',
    terms: [termId(15)],
  }),
};

const term16 = {
  id: 16,
  start: 1861,
  end: 1865,
  termEnd: diedInOffice({
    date: 'April 15, 1865',
    successorName: 'Andrew Johnson',
    reason: assassination({ assassin: 'John Wilkes Booth' }),
  }),
  president: presidentRecord({
    id: 116,
    name: 'Abraham Lincoln',
    portraitUrl: lincolnPortrait,
    portraitCredit: 'Painted by George P. A. Healy in 1869',
    terms: [termId(16)],
  }),
};

const term17 = {
  id: 17,
  start: 1865,
  end: 1869,
  termEnd: completed,
  president: presidentRecord({
    id: 117,
    name: 'Andrew Johnson',
    portraitUrl: johnsonPortrait,
    portraitCredit: 'Painted by Washington Bogart Cooper, after 1866',
    terms: [termId(17)],
  }),
};

const term18 = {
  id: 18,
  start: 1869,
  end: 1877,
  termEnd: completed,
  president: presidentRecord({
    id: 118,
    name: 'Ulysses S. Grant',
    portraitUrl: grantPortrait,
    portraitCredit: 'Painted by Thomas Le Clear, between 1875 and 1885',
    terms: [termId(18)],
  }),
};

const term19 = {
  id: 19,
  start: 1877,
  end: 1881,
  termEnd: completed,
  president: presidentRecord({
    id: 119,
    name: 'Rutherford B. Hayes',
    portraitUrl: hayesPortrait,
    portraitCredit: 'Painted by Daniel Huntington in 1884',
    terms: [termId(19)],
  }),
};

const term20 = {
  id: 20,
  start: 1881,
  end: 1881,
  termEnd: diedInOffice({
    date: 'September 19, 1881',
    successorName: 'Chester A. Arthur',
    reason: assassination({ assassin: 'Charles Guiteau' }),
  }),
  president: presidentRecord({
    id: 120,
    name: 'James A. Garfield',
    portraitUrl: garfieldPortrait,
    portraitCredit: 'Painted by Calvin Curtis in 1881',
    terms: [termId(20)],
  }),
};

const term21 = {
  id: 21,
  start: 1881,
  end: 1885,
  termEnd: completed,
  president: presidentRecord({
    id: 121,
    name: 'Chester A. Arthur',
    portraitUrl: arthurPortrait,
    portraitCredit: 'Painted by Daniel Huntington in 1885',
    terms: [termId(21)],
  }),
};

const term22 = {
  id: 22,
  start: 1885,
  end: 1889,
  termEnd: completed,
  president: presidentRecord({
    id: 122,
    name: 'Grover Cleveland',
    portraitUrl: clevelandPortrait,
    portraitCredit: 'Painted by Eastman Johnson in 1884',
    terms: [termId(22), termId(24)],
  }),
};

const term23 = {
  id: 23,
  start: 1889,
  end: 1893,
  termEnd: completed,
  president: presidentRecord({
    id: 123,
    name: 'Benjamin Harrison',
    portraitUrl: benjaminHarrisonPortrait,
    portraitCredit: 'Painted by Eastman Johnson in 1895',
    terms: [termId(23)],
  }),
};

const term24 = {
  id: 24,
  start: 1893,
  end: 1897,
  termEnd: completed,
  president: presidentRecord({
    id: 122,
    name: 'Grover Cleveland',
    portraitUrl: clevelandPortrait,
    portraitCredit: 'Painted by Eastman Johnson in 1884',
    terms: [termId(22), termId(24)],
  }),
};

const term25 = {
  id: 25,
  start: 1897,
  end: 1901,
  termEnd: diedInOffice({
    date: 'September 14, 1901',
    successorName: 'Theodore Roosevelt',
    reason: assassination({ assassin: 'Leon Czolgosz' }),
  }),
  president: presidentRecord({
    id: 124,
    name: 'William McKinley',
    portraitUrl: mckinleyPortrait,
    portraitCredit: 'Painted by Harriet Anderson Stubbs Murphy in 1902',
    terms: [termId(25)],
  }),
};

const term26 = {
  id: 26,
  start: 1901,
  end: 1909,
  termEnd: completed,
  president: presidentRecord({
    id: 125,
    name: 'Theodore Roosevelt',
    portraitUrl: rooseveltPortrait,
    portraitCredit: 'Painted by John Singer Sargent in 1903',
    terms: [termId(26)],
  }),
};

const term27 = {
  id: 27,
  start: 1909,
  end: 1913,
  termEnd: completed,
  president: presidentRecord({
    id: 126,
    name: 'William Howard Taft',
    portraitUrl: taftPortrait,
    portraitCredit: 'Painted by Anders Zorn in 1911',
    terms: [termId(27)],
  }),
};

const term28 = {
  id: 28,
  start: 1913,
  end: 1921,
  termEnd: completed,
  president: presidentRecord({
    id: 127,
    name: 'Woodrow Wilson',
    portraitUrl: wilsonPortrait,
    portraitCredit: 'Painted by Frank Graham Cootes in 1913',
    terms: [termId(28)],
  }),
};

const term29 = {
  id: 29,
  start: 1921,
  end: 1923,
  termEnd: diedInOffice({
    date: 'August 2, 1923',
    successorName: 'Calvin Coolidge',
    reason: medical({ reason: 'Likely a heart attack' }),
  }),
  president: presidentRecord({
    id: 128,
    name: 'Warren G. Harding',
    portraitUrl: hardingPortrait,
    portraitCredit: 'Painted by Edmund Hodgson Smart in June 1922',
    terms: [termId(29)],
  }),
};

const term30 = {
  id: 30,
  start: 1923,
  end: 1929,
  termEnd: completed,
  president: presidentRecord({
    id: 129,
    name: 'Calvin Coolidge',
    portraitUrl: coolidgePortrait,
    portraitCredit: 'Painted by Philip de László in 1926',
    terms: [termId(30)],
  }),
};

const term31 = {
  id: 31,
  start: 1929,
  end: 1933,
  termEnd: completed,
  president: presidentRecord({
    id: 130,
    name: 'Herbert Hoover',
    portraitUrl: hooverPortrait,
    portraitCredit: 'Painted by Edmund Charles Tarbell in 1921',
    terms: [termId(31)],
  }),
};

const term32 = {
  id: 32,
  start: 1933,
  end: 1945,
  termEnd: diedInOffice({
    date: 'April 12, 1945',
    successorName: 'Harry S. Truman',
    reason: medical({ reason: 'Cerebral hemorrhage' }),
  }),
  president: presidentRecord({
    id: 131,
    name: 'Franklin D. Roosevelt',
    portraitUrl: franklinRooseveltPortrait,
    portraitCredit: 'Painted by Douglas Chandor in 1945',
    terms: [termId(32)],
  }),
};

const term33 = {
  id: 33,
  start: 1945,
  end: 1953,
  termEnd: completed,
  president: presidentRecord({
    id: 132,
    name: 'Harry S. Truman',
    portraitUrl: trumanPortrait,
    portraitCredit: 'Painted by Greta Kempton in 1947',
    terms: [termId(33)],
  }),
};

const term34 = {
  id: 34,
  start: 1953,
  end: 1961,
  termEnd: completed,
  president: presidentRecord({
    id: 133,
    name: 'Dwight D. Eisenhower',
    portraitUrl: eisenhowerPortrait,
    portraitCredit: 'Painted by Thomas Edgar Stephens in 1947',
    terms: [termId(34)],
  }),
};

const term35 = {
  id: 35,
  start: 1961,
  end: 1963,
  termEnd: diedInOffice({
    date: 'November 22, 1963',
    successorName: 'Lyndon B. Johnson',
    reason: assassination({ assassin: 'Lee Harvey Oswald' }),
  }),
  president: presidentRecord({
    id: 134,
    name: 'John F. Kennedy',
    portraitUrl: kennedyPortrait,
    portraitCredit: 'Painted by Aaron Shikler in 1970',
    terms: [termId(35)],
  }),
};

const term36 = {
  id: 36,
  start: 1963,
  end: 1969,
  termEnd: completed,
  president: presidentRecord({
    id: 135,
    name: 'Lyndon B. Johnson',
    portraitUrl: lyndonJohnsonPortrait,
    portraitCredit: 'Painted by Elizabeth Shoumatoff in 1968',
    terms: [termId(36)],
  }),
};

const term37 = {
  id: 37,
  start: 1969,
  end: 1974,
  termEnd: resigned({
    effectiveDate: 'August 9, 1974',
    letterUrl:
      'https://www.archives.gov/files/historical-docs/doc-content/images/nixon-resignation-letter.pdf',
  }),
  president: presidentRecord({
    id: 136,
    name: 'Richard Nixon',
    portraitUrl: nixonPortrait,
    portraitCredit: 'Painted by James Anthony Wills in 1984',
    terms: [termId(37)],
  }),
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
    termRecord({
      id: 1,
      start: 1789,
      end: 1797,
      termEnd: completed,
      president: presidentId(101),
    }),
  ],
};

const adams = {
  id: 102,
  name: 'John Adams',
  portraitUrl: adamsPortrait,
  portraitCredit: 'Painted by Gilbert Stuart, about 1800 to 1815',
  terms: [
    termRecord({
      id: 2,
      start: 1797,
      end: 1801,
      termEnd: completed,
      president: presidentId(102),
    }),
  ],
};

const jefferson = {
  id: 103,
  name: 'Thomas Jefferson',
  portraitUrl: jeffersonPortrait,
  portraitCredit: 'Painted by Rembrandt Peale in 1800',
  terms: [
    termRecord({
      id: 3,
      start: 1801,
      end: 1809,
      termEnd: completed,
      president: presidentId(103),
    }),
  ],
};

const madison = {
  id: 104,
  name: 'James Madison',
  portraitUrl: madisonPortrait,
  portraitCredit: 'Painted by John Vanderlyn in 1816',
  terms: [
    termRecord({
      id: 4,
      start: 1809,
      end: 1817,
      termEnd: completed,
      president: presidentId(104),
    }),
  ],
};

const monroe = {
  id: 105,
  name: 'James Monroe',
  portraitUrl: monroePortrait,
  portraitCredit: 'Painted by Samuel F. B. Morse, about 1819',
  terms: [
    termRecord({
      id: 5,
      start: 1817,
      end: 1825,
      termEnd: completed,
      president: presidentId(105),
    }),
  ],
};

const quincyAdams = {
  id: 106,
  name: 'John Quincy Adams',
  portraitUrl: quincyAdamsPortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1858',
  terms: [
    termRecord({
      id: 6,
      start: 1825,
      end: 1829,
      termEnd: completed,
      president: presidentId(106),
    }),
  ],
};

const jackson = {
  id: 107,
  name: 'Andrew Jackson',
  portraitUrl: jacksonPortrait,
  portraitCredit: 'Painted by Ralph E. W. Earl',
  terms: [
    termRecord({
      id: 7,
      start: 1829,
      end: 1837,
      termEnd: completed,
      president: presidentId(107),
    }),
  ],
};

const vanBuren = {
  id: 108,
  name: 'Martin Van Buren',
  portraitUrl: vanBurenPortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1858',
  terms: [
    termRecord({
      id: 8,
      start: 1837,
      end: 1841,
      termEnd: completed,
      president: presidentId(108),
    }),
  ],
};

const harrison = {
  id: 109,
  name: 'William Henry Harrison',
  portraitUrl: harrisonPortrait,
  portraitCredit: 'Painted by Albert Gallatin Hoit in 1840',
  terms: [
    termRecord({
      id: 9,
      start: 1841,
      end: 1841,
      termEnd: diedInOffice({
        date: 'April 4, 1841',
        successorName: 'John Tyler',
        reason: medical({ reason: 'His doctors diagnosed pneumonia' }),
      }),
      president: presidentId(109),
    }),
  ],
};

const tyler = {
  id: 110,
  name: 'John Tyler',
  portraitUrl: tylerPortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1859',
  terms: [
    termRecord({
      id: 10,
      start: 1841,
      end: 1845,
      termEnd: completed,
      president: presidentId(110),
    }),
  ],
};

const polk = {
  id: 111,
  name: 'James K. Polk',
  portraitUrl: polkPortrait,
  portraitCredit: 'Painted by George P. A. Healy in January and February 1846',
  terms: [
    termRecord({
      id: 11,
      start: 1845,
      end: 1849,
      termEnd: completed,
      president: presidentId(111),
    }),
  ],
};

const taylor = {
  id: 112,
  name: 'Zachary Taylor',
  portraitUrl: taylorPortrait,
  portraitCredit: 'Painted by Joseph Henry Bush in 1848',
  terms: [
    termRecord({
      id: 12,
      start: 1849,
      end: 1850,
      termEnd: diedInOffice({
        date: 'July 9, 1850',
        successorName: 'Millard Fillmore',
        reason: medical({
          reason: 'His doctors diagnosed acute gastroenteritis',
        }),
      }),
      president: presidentId(112),
    }),
  ],
};

const fillmore = {
  id: 113,
  name: 'Millard Fillmore',
  portraitUrl: fillmorePortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1857',
  terms: [
    termRecord({
      id: 13,
      start: 1850,
      end: 1853,
      termEnd: completed,
      president: presidentId(113),
    }),
  ],
};

const pierce = {
  id: 114,
  name: 'Franklin Pierce',
  portraitUrl: piercePortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1858',
  terms: [
    termRecord({
      id: 14,
      start: 1853,
      end: 1857,
      termEnd: completed,
      president: presidentId(114),
    }),
  ],
};

const buchanan = {
  id: 115,
  name: 'James Buchanan',
  portraitUrl: buchananPortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1859',
  terms: [
    termRecord({
      id: 15,
      start: 1857,
      end: 1861,
      termEnd: completed,
      president: presidentId(115),
    }),
  ],
};

const lincoln = {
  id: 116,
  name: 'Abraham Lincoln',
  portraitUrl: lincolnPortrait,
  portraitCredit: 'Painted by George P. A. Healy in 1869',
  terms: [
    termRecord({
      id: 16,
      start: 1861,
      end: 1865,
      termEnd: diedInOffice({
        date: 'April 15, 1865',
        successorName: 'Andrew Johnson',
        reason: assassination({ assassin: 'John Wilkes Booth' }),
      }),
      president: presidentId(116),
    }),
  ],
};

const johnson = {
  id: 117,
  name: 'Andrew Johnson',
  portraitUrl: johnsonPortrait,
  portraitCredit: 'Painted by Washington Bogart Cooper, after 1866',
  terms: [
    termRecord({
      id: 17,
      start: 1865,
      end: 1869,
      termEnd: completed,
      president: presidentId(117),
    }),
  ],
};

const grant = {
  id: 118,
  name: 'Ulysses S. Grant',
  portraitUrl: grantPortrait,
  portraitCredit: 'Painted by Thomas Le Clear, between 1875 and 1885',
  terms: [
    termRecord({
      id: 18,
      start: 1869,
      end: 1877,
      termEnd: completed,
      president: presidentId(118),
    }),
  ],
};

const hayes = {
  id: 119,
  name: 'Rutherford B. Hayes',
  portraitUrl: hayesPortrait,
  portraitCredit: 'Painted by Daniel Huntington in 1884',
  terms: [
    termRecord({
      id: 19,
      start: 1877,
      end: 1881,
      termEnd: completed,
      president: presidentId(119),
    }),
  ],
};

const garfield = {
  id: 120,
  name: 'James A. Garfield',
  portraitUrl: garfieldPortrait,
  portraitCredit: 'Painted by Calvin Curtis in 1881',
  terms: [
    termRecord({
      id: 20,
      start: 1881,
      end: 1881,
      termEnd: diedInOffice({
        date: 'September 19, 1881',
        successorName: 'Chester A. Arthur',
        reason: assassination({ assassin: 'Charles Guiteau' }),
      }),
      president: presidentId(120),
    }),
  ],
};

const arthur = {
  id: 121,
  name: 'Chester A. Arthur',
  portraitUrl: arthurPortrait,
  portraitCredit: 'Painted by Daniel Huntington in 1885',
  terms: [
    termRecord({
      id: 21,
      start: 1881,
      end: 1885,
      termEnd: completed,
      president: presidentId(121),
    }),
  ],
};

const cleveland = {
  id: 122,
  name: 'Grover Cleveland',
  portraitUrl: clevelandPortrait,
  portraitCredit: 'Painted by Eastman Johnson in 1884',
  terms: [
    termRecord({
      id: 22,
      start: 1885,
      end: 1889,
      termEnd: completed,
      president: presidentId(122),
    }),
    termRecord({
      id: 24,
      start: 1893,
      end: 1897,
      termEnd: completed,
      president: presidentId(122),
    }),
  ],
};

const benjaminHarrison = {
  id: 123,
  name: 'Benjamin Harrison',
  portraitUrl: benjaminHarrisonPortrait,
  portraitCredit: 'Painted by Eastman Johnson in 1895',
  terms: [
    termRecord({
      id: 23,
      start: 1889,
      end: 1893,
      termEnd: completed,
      president: presidentId(123),
    }),
  ],
};

const mckinley = {
  id: 124,
  name: 'William McKinley',
  portraitUrl: mckinleyPortrait,
  portraitCredit: 'Painted by Harriet Anderson Stubbs Murphy in 1902',
  terms: [
    termRecord({
      id: 25,
      start: 1897,
      end: 1901,
      termEnd: diedInOffice({
        date: 'September 14, 1901',
        successorName: 'Theodore Roosevelt',
        reason: assassination({ assassin: 'Leon Czolgosz' }),
      }),
      president: presidentId(124),
    }),
  ],
};

const roosevelt = {
  id: 125,
  name: 'Theodore Roosevelt',
  portraitUrl: rooseveltPortrait,
  portraitCredit: 'Painted by John Singer Sargent in 1903',
  terms: [
    termRecord({
      id: 26,
      start: 1901,
      end: 1909,
      termEnd: completed,
      president: presidentId(125),
    }),
  ],
};

const taft = {
  id: 126,
  name: 'William Howard Taft',
  portraitUrl: taftPortrait,
  portraitCredit: 'Painted by Anders Zorn in 1911',
  terms: [
    termRecord({
      id: 27,
      start: 1909,
      end: 1913,
      termEnd: completed,
      president: presidentId(126),
    }),
  ],
};

const wilson = {
  id: 127,
  name: 'Woodrow Wilson',
  portraitUrl: wilsonPortrait,
  portraitCredit: 'Painted by Frank Graham Cootes in 1913',
  terms: [
    termRecord({
      id: 28,
      start: 1913,
      end: 1921,
      termEnd: completed,
      president: presidentId(127),
    }),
  ],
};

const harding = {
  id: 128,
  name: 'Warren G. Harding',
  portraitUrl: hardingPortrait,
  portraitCredit: 'Painted by Edmund Hodgson Smart in June 1922',
  terms: [
    termRecord({
      id: 29,
      start: 1921,
      end: 1923,
      termEnd: diedInOffice({
        date: 'August 2, 1923',
        successorName: 'Calvin Coolidge',
        reason: medical({ reason: 'Likely a heart attack' }),
      }),
      president: presidentId(128),
    }),
  ],
};

const coolidge = {
  id: 129,
  name: 'Calvin Coolidge',
  portraitUrl: coolidgePortrait,
  portraitCredit: 'Painted by Philip de László in 1926',
  terms: [
    termRecord({
      id: 30,
      start: 1923,
      end: 1929,
      termEnd: completed,
      president: presidentId(129),
    }),
  ],
};

const hoover = {
  id: 130,
  name: 'Herbert Hoover',
  portraitUrl: hooverPortrait,
  portraitCredit: 'Painted by Edmund Charles Tarbell in 1921',
  terms: [
    termRecord({
      id: 31,
      start: 1929,
      end: 1933,
      termEnd: completed,
      president: presidentId(130),
    }),
  ],
};

const franklinRoosevelt = {
  id: 131,
  name: 'Franklin D. Roosevelt',
  portraitUrl: franklinRooseveltPortrait,
  portraitCredit: 'Painted by Douglas Chandor in 1945',
  terms: [
    termRecord({
      id: 32,
      start: 1933,
      end: 1945,
      termEnd: diedInOffice({
        date: 'April 12, 1945',
        successorName: 'Harry S. Truman',
        reason: medical({ reason: 'Cerebral hemorrhage' }),
      }),
      president: presidentId(131),
    }),
  ],
};

const truman = {
  id: 132,
  name: 'Harry S. Truman',
  portraitUrl: trumanPortrait,
  portraitCredit: 'Painted by Greta Kempton in 1947',
  terms: [
    termRecord({
      id: 33,
      start: 1945,
      end: 1953,
      termEnd: completed,
      president: presidentId(132),
    }),
  ],
};

const eisenhower = {
  id: 133,
  name: 'Dwight D. Eisenhower',
  portraitUrl: eisenhowerPortrait,
  portraitCredit: 'Painted by Thomas Edgar Stephens in 1947',
  terms: [
    termRecord({
      id: 34,
      start: 1953,
      end: 1961,
      termEnd: completed,
      president: presidentId(133),
    }),
  ],
};

const kennedy = {
  id: 134,
  name: 'John F. Kennedy',
  portraitUrl: kennedyPortrait,
  portraitCredit: 'Painted by Aaron Shikler in 1970',
  terms: [
    termRecord({
      id: 35,
      start: 1961,
      end: 1963,
      termEnd: diedInOffice({
        date: 'November 22, 1963',
        successorName: 'Lyndon B. Johnson',
        reason: assassination({ assassin: 'Lee Harvey Oswald' }),
      }),
      president: presidentId(134),
    }),
  ],
};

const lyndonJohnson = {
  id: 135,
  name: 'Lyndon B. Johnson',
  portraitUrl: lyndonJohnsonPortrait,
  portraitCredit: 'Painted by Elizabeth Shoumatoff in 1968',
  terms: [
    termRecord({
      id: 36,
      start: 1963,
      end: 1969,
      termEnd: completed,
      president: presidentId(135),
    }),
  ],
};

const nixon = {
  id: 136,
  name: 'Richard Nixon',
  portraitUrl: nixonPortrait,
  portraitCredit: 'Painted by James Anthony Wills in 1984',
  terms: [
    termRecord({
      id: 37,
      start: 1969,
      end: 1974,
      termEnd: resigned({
        effectiveDate: 'August 9, 1974',
        letterUrl:
          'https://www.archives.gov/files/historical-docs/doc-content/images/nixon-resignation-letter.pdf',
      }),
      president: presidentId(136),
    }),
  ],
};

const johnAdams = { id: '1', name: 'John Adams', nickname: 'His Rotundity' };
const thomasJefferson = {
  id: '2',
  name: 'Thomas Jefferson',
  nickname: 'Long Tom',
};
const aaronBurr = { id: '3', name: 'Aaron Burr', nickname: null };

export const responses: Readonly<Record<string, unknown>> = {
  '/terms/1': some(term1),
  '/terms/2': some(term2),
  '/terms/3': some(term3),
  '/terms/4': some(term4),
  '/terms/5': some(term5),
  '/terms/6': some(term6),
  '/terms/7': some(term7),
  '/terms/8': some(term8),
  '/terms/9': some(term9),
  '/terms/10': some(term10),
  '/terms/11': some(term11),
  '/terms/12': some(term12),
  '/terms/13': some(term13),
  '/terms/14': some(term14),
  '/terms/15': some(term15),
  '/terms/16': some(term16),
  '/terms/17': some(term17),
  '/terms/18': some(term18),
  '/terms/19': some(term19),
  '/terms/20': some(term20),
  '/terms/21': some(term21),
  '/terms/22': some(term22),
  '/terms/23': some(term23),
  '/terms/24': some(term24),
  '/terms/25': some(term25),
  '/terms/26': some(term26),
  '/terms/27': some(term27),
  '/terms/28': some(term28),
  '/terms/29': some(term29),
  '/terms/30': some(term30),
  '/terms/31': some(term31),
  '/terms/32': some(term32),
  '/terms/33': some(term33),
  '/terms/34': some(term34),
  '/terms/35': some(term35),
  '/terms/36': some(term36),
  '/terms/37': some(term37),
  '/terms/38': none,

  '/terms/1/predecessor': none,
  '/terms/2/predecessor': some(term1),
  '/terms/3/predecessor': some(term2),
  '/terms/4/predecessor': some(term3),
  '/terms/5/predecessor': some(term4),
  '/terms/6/predecessor': some(term5),
  '/terms/7/predecessor': some(term6),
  '/terms/8/predecessor': some(term7),
  '/terms/9/predecessor': some(term8),
  '/terms/10/predecessor': some(term9),
  '/terms/11/predecessor': some(term10),
  '/terms/12/predecessor': some(term11),
  '/terms/13/predecessor': some(term12),
  '/terms/14/predecessor': some(term13),
  '/terms/15/predecessor': some(term14),
  '/terms/16/predecessor': some(term15),
  '/terms/17/predecessor': some(term16),
  '/terms/18/predecessor': some(term17),
  '/terms/19/predecessor': some(term18),
  '/terms/20/predecessor': some(term19),
  '/terms/21/predecessor': some(term20),
  '/terms/22/predecessor': some(term21),
  '/terms/23/predecessor': some(term22),
  '/terms/24/predecessor': some(term23),
  '/terms/25/predecessor': some(term24),
  '/terms/26/predecessor': some(term25),
  '/terms/27/predecessor': some(term26),
  '/terms/28/predecessor': some(term27),
  '/terms/29/predecessor': some(term28),
  '/terms/30/predecessor': some(term29),
  '/terms/31/predecessor': some(term30),
  '/terms/32/predecessor': some(term31),
  '/terms/33/predecessor': some(term32),
  '/terms/34/predecessor': some(term33),
  '/terms/35/predecessor': some(term34),
  '/terms/36/predecessor': some(term35),
  '/terms/37/predecessor': some(term36),
  '/terms/38/predecessor': some(term37),

  '/terms/1/successor': some(term2),
  '/terms/2/successor': some(term3),
  '/terms/3/successor': some(term4),
  '/terms/4/successor': some(term5),
  '/terms/5/successor': some(term6),
  '/terms/6/successor': some(term7),
  '/terms/7/successor': some(term8),
  '/terms/8/successor': some(term9),
  '/terms/9/successor': some(term10),
  '/terms/10/successor': some(term11),
  '/terms/11/successor': some(term12),
  '/terms/12/successor': some(term13),
  '/terms/13/successor': some(term14),
  '/terms/14/successor': some(term15),
  '/terms/15/successor': some(term16),
  '/terms/16/successor': some(term17),
  '/terms/17/successor': some(term18),
  '/terms/18/successor': some(term19),
  '/terms/19/successor': some(term20),
  '/terms/20/successor': some(term21),
  '/terms/21/successor': some(term22),
  '/terms/22/successor': some(term23),
  '/terms/23/successor': some(term24),
  '/terms/24/successor': some(term25),
  '/terms/25/successor': some(term26),
  '/terms/26/successor': some(term27),
  '/terms/27/successor': some(term28),
  '/terms/28/successor': some(term29),
  '/terms/29/successor': some(term30),
  '/terms/30/successor': some(term31),
  '/terms/31/successor': some(term32),
  '/terms/32/successor': some(term33),
  '/terms/33/successor': some(term34),
  '/terms/34/successor': some(term35),
  '/terms/35/successor': some(term36),
  '/terms/36/successor': some(term37),
  '/terms/37/successor': none,
  '/terms/38/successor': none,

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
  '/graphql?query=query ($v0: ID!, $v1: Int!) { firstVicePresident { id name nickname } vicePresident__v0: vicePresident(id: $v0) { id name nickname } vicePresidentCount__v1: vicePresidentCount(until: $v1) vicePresidents { id name nickname } }&variables={"v0":"3","v1":1805}':
    {
      data: {
        firstVicePresident: johnAdams,
        vicePresident__v0: aaronBurr,
        vicePresidentCount__v1: 3,
        vicePresidents: [johnAdams, thomasJefferson, aaronBurr],
      },
    },
  '/graphql?query=query ($id: ID!) { node(id: $id) { ... on VicePresident { id homeState } } }&variables={"id":"3"}':
    { data: { node: { id: '3', homeState: 'New York' } } },
};
