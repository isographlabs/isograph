import { useState } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';

// `width` is a prop, not an argument, because it changes only how the
// portrait renders. The portraits are 4 by 5.
export const Portrait = iso(`
  field President.Portrait
  "The height scales with the requested width to preserve the image proportions."
  {
    name,
    portraitUrl,
    portraitCredit,
  }
`)(({ data }) => {
  log('constructing', 'President.Portrait');
  return function PortraitComponent({ width }: { readonly width: number }) {
    // A browser paints a WebP that is still arriving from the top down. The
    // portrait stays hidden until the whole image has loaded.
    const [loaded, setLoaded] = useState(false);
    return (
      <img
        className={loaded ? 'portrait' : 'portrait portrait-loading'}
        onLoad={() => setLoaded(true)}
        src={data.portraitUrl}
        alt={`Portrait of ${data.name}. ${data.portraitCredit}.`}
        width={width}
        height={(width * 5) / 4}
      />
    );
  };
});
