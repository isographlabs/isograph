import { iso } from '../../__isograph/iso';
import { log } from '../../log';

// A component is a field. Its selection set declares the data that it needs,
// and its function receives that data and returns a React component. Other
// fields select `Portrait` by name and render what they get.
//
// The width is a prop of the component because it changes only how the
// portrait is rendered. The portraits are 4 by 5.
export const Portrait = iso(`
  field President.Portrait {
    name
    portraitUrl
    portraitCredit
  }
`)(({ data }) => {
  log('creating', 'President.Portrait');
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
