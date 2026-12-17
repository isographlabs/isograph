import { iso } from '../../__isograph/iso';
import { log } from '../../log';

// `width` is a prop, not an argument, because it changes only how the
// portrait renders. The portraits are 4 by 5.
export const Portrait = iso(`
  field President.Portrait {
    name
    portraitUrl
    portraitCredit
  }
`)(({ data }) => {
  log('constructing', 'President.Portrait');
  return function PortraitComponent({ width }: { readonly width: number }) {
    return (
      <img
        className="portrait"
        src={data.portraitUrl}
        alt={`Portrait of ${data.name}. ${data.portraitCredit}.`}
        width={width}
        height={(width * 5) / 4}
      />
    );
  };
});
