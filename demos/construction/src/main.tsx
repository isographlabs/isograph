import { createRoot } from 'react-dom/client';
import { App } from './App';

const container = document.getElementById('root');
if (container == null) {
  throw new Error('index.html has no #root element.');
}
// No React.StrictMode: in development it mounts, unmounts and remounts every component, so App's effect would
// construct the entrypoint twice and start every request twice. This demo constructs it exactly once.
createRoot(container).render(<App />);
