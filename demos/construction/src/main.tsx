import { createRoot } from 'react-dom/client';
import { App } from './application/App';
import './styles.css';

const container = document.getElementById('root');
if (container == null) {
  throw new Error('index.html has no #root element.');
}
// No React.StrictMode: in development it runs every effect's cleanup once
// after mounting, which would destroy the entrypoint of the route on show.
createRoot(container).render(<App />);
