// Mirrors demos/construction/src/main.tsx and App.tsx, with the DOM in place of React.
// const loadHomePage = iso(`entrypoint Query.HomePage`);
// The Babel plugin would replace the literal with this import.
import loadHomePage from './__isograph/Query/HomePage/entrypoint';
import { element } from './dom';
import { subscribeToLog } from './log';

const container = document.getElementById('root');
if (container == null) {
  throw new Error('index.html has no #root element.');
}

// The log under the page. It subscribes before construction, so it shows every entry.
const logList = element('ul', {});
subscribeToLog((entry) => {
  logList.append(
    element(
      'li',
      {},
      element('code', {}, `${entry.ms} ms`),
      ` ${entry.message}`,
    ),
  );
});

// Constructs the entrypoint exactly once, on page load. Construction starts the /user request; every later request
// starts in a field's constructor when the data it depends on arrives. Rendering HomePage only reads values.
const [HomePage, cleanup] = loadHomePage({});
container.append(HomePage({}), logList);

// The cleanup calls every field's cleanup, which cancels any request still in flight. It runs on `pagehide`, which
// fires whenever the page is navigated away from or closed; `unload` does not fire reliably and blocks the
// back/forward cache. A page restored from that cache after `pagehide` keeps showing what it showed, and a request the cleanup cancelled never settles.
window.addEventListener('pagehide', cleanup, { once: true });
