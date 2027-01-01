import { createRoot } from 'react-dom/client';
import { iso } from './__isograph/iso';
import { voice } from './__isograph/plugins/test/voice';

const [SillyPage] = iso(`fn() => SillyPage`)({ voice });

createRoot(document.getElementById('root')!).render(<SillyPage />);
