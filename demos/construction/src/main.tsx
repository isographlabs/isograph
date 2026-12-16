import { createRoot } from 'react-dom/client';
import { App } from './application/App';
import './styles.css';

const container = document.getElementById('root');
if (container == null) {
  throw new Error('index.html has no #root element.');
}
// No React.StrictMode: in development it mounts, unmounts and remounts every
// component, so App's effect would construct the entrypoint of the first tab,
// destroy it and construct it again. This demo constructs an entrypoint once
// each time its tab is selected.
createRoot(container).render(<App />);
