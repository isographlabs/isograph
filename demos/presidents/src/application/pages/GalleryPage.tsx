import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { type ReactNode, Suspense } from 'react';
import type { Root__GalleryPage__param } from '../../__isograph/entities/Root/fields/GalleryPage/param_type';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { EmptyFrame, Frame, PendingFrame } from '../components/Frame';

export const GalleryPage = iso(`
  field Root.GalleryPage(termId: TermId) @description(
    "The previous and next presidents flank the selected portrait."
  ) => Cell* {
    Result* Async* Option* term(termId) {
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
    predecessor: Result* Async* Option* neighbor(termId, Neighbor.Predecessor) {
      Card
    }
    successor: Result* Async* Option* neighbor(termId, Neighbor.Successor) {
      Card
    }
    Stepper(termId)
  }
`)(({ data, parameters: { termId } }) => {
  log('constructing', `Root.GalleryPage(${termId})`);
  return function GalleryPageComponent({ onSelect }: SelectProps) {
    const { term, predecessor, successor, Stepper } = useCell(data);
    const neighborPending = (
      <CardPlaceholder>
        <PendingFrame>Loading…</PendingFrame>
      </CardPlaceholder>
    );
    const heroPending = (
      <HeroPlaceholder>
        <PendingFrame>Loading…</PendingFrame>
      </HeroPlaceholder>
    );
    return (
      <main className="gallery-page">
        <div className="wall">
          <section className="flank">
            <h3 className="flank-label">Preceded by</h3>
            <Suspense fallback={neighborPending}>
              <NeighborCard
                neighbor={predecessor}
                noneNote="Someone had to be first"
                onSelect={onSelect}
              />
            </Suspense>
          </section>
          <figure className="hero">
            <Suspense fallback={heroPending}>
              <Hero term={term} />
            </Suspense>
          </figure>
          <section className="flank">
            <h3 className="flank-label">Succeeded by</h3>
            <Suspense fallback={neighborPending}>
              <NeighborCard
                neighbor={successor}
                noneNote="Not in the collection"
                onSelect={onSelect}
              />
            </Suspense>
          </section>
        </div>
        <Stepper onSelect={onSelect} />
      </main>
    );
  };
});

type Page = ReturnType<Root__GalleryPage__param['data']['getUnsafe']>;

function NeighborCard({
  neighbor,
  noneNote,
  onSelect,
}: SelectProps & {
  readonly neighbor: Page['predecessor' | 'successor'];
  readonly noneNote: string;
}) {
  if (neighbor.kind === 'Result.Err') {
    return (
      <CardPlaceholder>
        <EmptyFrame>The term did not load.</EmptyFrame>
      </CardPlaceholder>
    );
  }
  const term = readAsync(neighbor.value);
  if (term.kind === 'Option.None') {
    return (
      <CardPlaceholder>
        <EmptyFrame>{noneNote}</EmptyFrame>
      </CardPlaceholder>
    );
  }
  const { Card } = term.value;
  return <Card onSelect={onSelect} />;
}

function Hero({ term }: { readonly term: Page['term'] }) {
  if (term.kind === 'Result.Err') {
    return (
      <HeroPlaceholder>
        <EmptyFrame>The president did not load.</EmptyFrame>
      </HeroPlaceholder>
    );
  }
  const loadedTerm = readAsync(term.value);
  if (loadedTerm.kind === 'Option.None') {
    return (
      <HeroPlaceholder>
        <EmptyFrame>No such president.</EmptyFrame>
      </HeroPlaceholder>
    );
  }
  const { president, Nameplate } = loadedTerm.value;
  const { ZoomablePortrait, RevealFunFact, BiographySection } = president.fetch;
  return (
    <>
      <Frame>
        <ZoomablePortrait />
      </Frame>
      <div className="hero-text">
        <Suspense
          fallback={<figcaption className="nameplate">Loading…</figcaption>}
        >
          <Nameplate />
        </Suspense>
        <RevealFunFact />
        <Suspense fallback={<div className="biography">Loading…</div>}>
          <BiographySection />
        </Suspense>
      </div>
    </>
  );
}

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
