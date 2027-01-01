import { useCell } from '@isograph/react';
import { useState } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';

// `width` is a prop, not an argument, because it changes only how the
// portrait renders. The portraits are 4 by 5.
export const Portrait = iso(`
  field President.Portrait @description(
    "The image stays hidden until it has finished loading."
  ) => {
    name
    portrait: {
      url: portraitUrl
      credit: portraitCredit
    }
    isFavorite
  }
`)(({ data }) => {
  log('constructing', `President(${data.getUnsafe().name}).Portrait`);
  return function PortraitComponent({ width }: { readonly width: number }) {
    const { name, portrait, isFavorite } = useCell(data);
    const favorite = useCell(isFavorite) === 'true';
    // A browser paints a WebP that is still arriving from the top down. The
    // portrait stays hidden until the whole image has loaded.
    const [loaded, setLoaded] = useState(false);
    return (
      <>
        <img
          className={loaded ? 'portrait' : 'portrait portrait-loading'}
          onLoad={() => setLoaded(true)}
          src={portrait.url}
          alt={`Portrait of ${name}. ${portrait.credit}.`}
          width={width}
          height={(width * 5) / 4}
        />
        {favorite && (
          <span className="favorite-medal" role="img" aria-label="Favorite" />
        )}
      </>
    );
  };
});
