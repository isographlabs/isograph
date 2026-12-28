import CodeBlock from './CodeBlock';

export default function () {
  return (
    <div className="padding-bottom--xl padding-top--xl">
      <div className="container">
        <div className="row">
          <div className="col">
            {/* <div className="kicker">Show me the money</div> */}
            <h2 className="text--center margin-bottom--lg">Fetching data</h2>
          </div>
        </div>

        <div className="row">
          <div className="col col--5">
            <p>
              Those components aren't doing much on their own. Somehow, we need
              to make a network request for the data and render a page. Here the
              page is <code>PetPage</code>, a component on the type{' '}
              <code>Root</code> that selects the <code>PetCard</code> of one
              pet.
            </p>
            <p>
              We start by writing{' '}
              <code>iso(`fn(id: PetId) =&gt; PetPage(id)`)</code>. This gives us
              a function that constructs the <code>PetPage</code> component and
              every field that it needs, directly or through another field.
            </p>
            <p>
              Next, we call this function. Isograph does not send requests
              itself. The field that leads to the pet is a function that we
              write, and the call runs it, which makes the network request
              before React renders anything.
            </p>
            <p>
              The call gives us the component and a cleanup function. We render
              the component, and we call the cleanup function when we remove the
              page.
            </p>
          </div>
          <div className="col col--7">
            <CodeBlock language="tsx">{resolverDefinition.trim()}</CodeBlock>
          </div>
        </div>
      </div>
    </div>
  );
}

const resolverDefinition = `
import { brand } from '@isograph/runtime';
import { createRoot } from 'react-dom/client';
import { iso } from './__isograph/iso';
import type { PetId } from './__isograph/types';

const loadPetPage = iso(\`fn(id: PetId) => PetPage(id)\`);

const [PetPage, cleanup] = loadPetPage({}, brand<PetId>('p1'));

const root = createRoot(document.getElementById('root')!);
root.render(<PetPage />);

export function closePage() {
  root.unmount();
  cleanup();
}
`;
