import { createRoot } from 'react-dom/client';
import { GithubBrowserApp } from './GithubBrowserApp';
import './githubBrowser.css';

const element = document.getElementById('root');
if (element == null) throw new Error('The GitHub browser has no root element.');
createRoot(element).render(<GithubBrowserApp />);
