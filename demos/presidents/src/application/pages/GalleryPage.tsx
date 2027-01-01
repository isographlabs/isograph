import { useCell } from '@isograph/react';
import type { ReactNode } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { EmptyFrame, Frame, PendingFrame } from '../components/Frame';

export const GalleryPage = iso(`
  field Root.GalleryPage(termId: TermId) @description(
    "The previous and next presidents flank the selected portrait."
  ) => {
    hero: Cell* Async* Result* Option* {
      term(termId) {
        president {
          fetch {
            tabTitle
            ZoomablePortrait
            RevealFunFact
            BiographySection
          }
        }
        Nameplate
      }
    }
    predecessor: Cell* Async* Result* Option* {
      neighbor(termId, Neighbor.Predecessor) {
        Card
      }
    }
    successor: Cell* Async* Result* Option* {
      neighbor(termId, Neighbor.Successor) {
        Card
      }
    }
    Stepper(termId)
  }
`)(({ data, parameters: { termId } }) => {
  log('constructing', `Root.GalleryPage(${termId})`);
  const { Stepper } = data;
  return function GalleryPageComponent({ onSelect }: SelectProps) {
    const hero = useCell(data.hero);
    const predecessor = useCell(data.predecessor);
    const successor = useCell(data.successor);
    const neighborCard = (neighbor: typeof predecessor, noneNote: string) => {
      if (neighbor.kind === 'Async.Pending') {
        return (
          <CardPlaceholder>
            <PendingFrame>Loading…</PendingFrame>
          </CardPlaceholder>
        );
      }
      if (neighbor.value.kind === 'Result.Err') {
        return (
          <CardPlaceholder>
            <EmptyFrame>The term did not load.</EmptyFrame>
          </CardPlaceholder>
        );
      }
      if (neighbor.value.value.kind === 'Option.None') {
        return (
          <CardPlaceholder>
            <EmptyFrame>{noneNote}</EmptyFrame>
          </CardPlaceholder>
        );
      }
      const { Card } = neighbor.value.value.value.neighbor;
      return <Card onSelect={onSelect} />;
    };
    const heroContent = () => {
      if (hero.kind === 'Async.Pending') {
        return (
          <HeroPlaceholder>
            <PendingFrame>Loading…</PendingFrame>
          </HeroPlaceholder>
        );
      }
      if (hero.value.kind === 'Result.Err') {
        return (
          <HeroPlaceholder>
            <EmptyFrame>The president did not load.</EmptyFrame>
          </HeroPlaceholder>
        );
      }
      if (hero.value.value.kind === 'Option.None') {
        return (
          <HeroPlaceholder>
            <EmptyFrame>No such president.</EmptyFrame>
          </HeroPlaceholder>
        );
      }
      const { president, Nameplate } = hero.value.value.value.term;
      const { ZoomablePortrait, RevealFunFact, BiographySection } =
        president.fetch;
      return (
        <>
          <Frame>
            <ZoomablePortrait />
          </Frame>
          <div className="hero-text">
            <Nameplate />
            <RevealFunFact />
            <BiographySection />
          </div>
        </>
      );
    };
    return (
      <main className="gallery-page">
        <div className="wall">
          <section className="flank">
            <h3 className="flank-label">Preceded by</h3>
            {neighborCard(predecessor, 'Someone had to be first')}
          </section>
          <figure className="hero">{heroContent()}</figure>
          <section className="flank">
            <h3 className="flank-label">Succeeded by</h3>
            {neighborCard(successor, 'Not in the collection')}
          </section>
        </div>
        <Stepper onSelect={onSelect} />
      </main>
    );
  };
});

function CardPlaceholder({ children }: { readonly children: ReactNode }) {
  return (
    <span className="card card-placeholder">
      {children}
      <span className="card-name">&nbsp;</span>
      <span className="card-meta">&nbsp;</span>
    </span>
  );
}

function HeroPlaceholder({ children }: { readonly children: ReactNode }) {
  return (
    <>
      {children}
      <div className="hero-text" />
    </>
  );
}
