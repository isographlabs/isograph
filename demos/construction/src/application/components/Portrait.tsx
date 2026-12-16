import { iso } from '../../__isograph/iso';
import { log } from '../../log';

// A component is a field. Its selection set declares the data that it needs,
// and its function receives that data and returns a React component. Other
// fields select `Portrait` by name and render what they get.
export const Portrait = iso(`
  field President.Portrait {
    name
    portraitUrl
    portraitCredit
  }
`)(({ data }) => {
  // Each field of the demo writes a line to the demo's log when it is
  // constructed. An application would not.
  log('creating', 'President.Portrait');
  return function PortraitComponent() {
    return (
      <img
        className="portrait"
        src={data.portraitUrl}
        alt={`Portrait of ${data.name}. ${data.portraitCredit}.`}
        width={560}
        height={700}
      />
    );
  };
});
