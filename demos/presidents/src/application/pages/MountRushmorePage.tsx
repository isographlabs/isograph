import { useCell } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { ReadCell } from '../ReadCell';

export const MountRushmorePage = iso(`
  field Root.MountRushmorePage @description(
    "Each of the four portraits appears as soon as its request finishes."
  ) => Cell* {
    washington: match term(TermId(1)) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            Card
          }
        }
      }
    }
    jefferson: match term(TermId(3)) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            Card
          }
        }
      }
    }
    roosevelt: match term(TermId(26)) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            Card
          }
        }
      }
    }
    lincoln: match term(TermId(16)) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            Card
          }
        }
      }
    }
    silly {
      uppercase
    }
    sillyPet {
      name
      shout
      birthday
      bring<String>("a ball")
      greeting
      mood {
        when Hungry {
          wants
        }
      }
      toys {
        first
        second
      }
    }
    log("Mount Rushmore")
  }
`)(({ data }) => {
  log('constructing', 'Root.MountRushmorePage');
  return function MountRushmorePageComponent({ onSelect }: SelectProps) {
    const { washington, jefferson, roosevelt, lincoln, silly, sillyPet } =
      useCell(data);
    const faces = [washington, jefferson, roosevelt, lincoln];
    return (
      <main className="mountain-page">
        <h2 className="headline">Mount Rushmore</h2>
        <p className="standfirst">
          Each face is a separate request. Select a face to open it in the
          Gallery.
        </p>
        <div className="mountain">
          <Mountain />
          <ol className="faces">
            {faces.map((face, index) => (
              <li key={index} className="face">
                <ReadCell cell={face}>
                  {(term) => {
                    if (term.kind === 'Async.Pending') {
                      return <span className="face-pending">Loading…</span>;
                    }
                    if (term.value.kind === 'Result.Err') {
                      return (
                        <span className="face-pending">
                          The term did not load.
                        </span>
                      );
                    }
                    if (term.value.value.kind === 'Option.None') {
                      return (
                        <span className="face-pending">No such president.</span>
                      );
                    }
                    const { Card } = term.value.value.value;
                    return <Card onSelect={onSelect} />;
                  }}
                </ReadCell>
              </li>
            ))}
          </ol>
        </div>
        <p>{silly.uppercase}</p>
        <p>
          {sillyPet.greeting} {sillyPet.shout} {sillyPet.name} wants{' '}
          {sillyPet.mood.Hungry?.wants}, brings {sillyPet.bring} and hides{' '}
          {sillyPet.toys.first} and {sillyPet.toys.second}. {sillyPet.name} was
          born in {sillyPet.birthday.value?.getFullYear()}.
        </p>
      </main>
    );
  };
});

export const greeting = iso(`
  field SillyPet.greeting
`)(({ self }) => `Hello, ${self.name}.`);

function Mountain() {
  return (
    <svg
      className="mountain-outline"
      viewBox="0 0 800 400"
      preserveAspectRatio="none"
      aria-hidden="true"
    >
      <path
        className="mountain-bluff"
        d="M0 400 L0 118 L48 92 L92 60 L150 38 L212 26 L262 46 L322 28 L384 50 L442 32 L502 54 L562 40 L622 66 L690 58 L742 92 L800 84 L800 400 Z"
      />
      <path
        className="mountain-cracks"
        d="M212 26 L198 120 L214 215 L202 300 M384 50 L404 150 L390 240 L402 296 M562 40 L596 130 L582 225 L594 300 M92 60 L100 96 M322 28 L314 62 M690 58 L698 90"
      />
      <path
        className="mountain-slope"
        d="M0 400 L0 318 L90 296 L200 312 L330 292 L450 310 L580 294 L700 312 L800 298 L800 400 Z"
      />
      <path
        className="mountain-pines"
        d="M-6 400 L3 376 L12 400 Z M8 400 L15 380 L22 400 Z M16 400 L23 372 L30 400 Z M24 400 L31 364 L38 400 Z M36 400 L43 380 L50 400 Z M46 400 L56 380 L66 400 Z M64 400 L71 364 L78 400 Z M74 400 L81 364 L88 400 Z M86 400 L94 364 L102 400 Z M100 400 L110 380 L120 400 Z M118 400 L125 364 L132 400 Z M130 400 L139 368 L148 400 Z M146 400 L153 364 L160 400 Z M156 400 L164 380 L172 400 Z M166 400 L174 372 L182 400 Z M180 400 L187 364 L194 400 Z M192 400 L200 368 L208 400 Z M202 400 L212 372 L222 400 Z M218 400 L228 372 L238 400 Z M234 400 L242 376 L250 400 Z M244 400 L252 380 L260 400 Z M254 400 L263 364 L272 400 Z M268 400 L277 368 L286 400 Z M282 400 L289 380 L296 400 Z M290 400 L300 376 L310 400 Z M306 400 L314 368 L322 400 Z M318 400 L325 380 L332 400 Z M326 400 L335 372 L344 400 Z M338 400 L347 364 L356 400 Z M352 400 L362 380 L372 400 Z M370 400 L379 368 L388 400 Z M382 400 L389 380 L396 400 Z M390 400 L399 364 L408 400 Z M402 400 L412 372 L422 400 Z M416 400 L426 372 L436 400 Z M434 400 L444 372 L454 400 Z M452 400 L459 368 L466 400 Z M464 400 L472 372 L480 400 Z M478 400 L486 368 L494 400 Z M490 400 L500 380 L510 400 Z M508 400 L518 368 L528 400 Z M522 400 L531 376 L540 400 Z M536 400 L545 368 L554 400 Z M550 400 L560 376 L570 400 Z M568 400 L575 376 L582 400 Z M580 400 L588 376 L596 400 Z M594 400 L604 364 L614 400 Z M612 400 L621 372 L630 400 Z M628 400 L636 368 L644 400 Z M638 400 L647 364 L656 400 Z M650 400 L659 376 L668 400 Z M662 400 L669 368 L676 400 Z M670 400 L680 368 L690 400 Z M686 400 L696 380 L706 400 Z M702 400 L712 380 L722 400 Z M720 400 L727 376 L734 400 Z M730 400 L738 380 L746 400 Z M742 400 L749 380 L756 400 Z M754 400 L762 364 L770 400 Z M768 400 L777 364 L786 400 Z M784 400 L791 376 L798 400 Z M792 400 L802 376 L812 400 Z"
      />
    </svg>
  );
}
