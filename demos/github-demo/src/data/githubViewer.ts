import { iso } from '../__isograph/iso';
import { githubSelectedData } from './githubSelectedData';

export const SignedInViewer = iso(`
  field Root.SignedInViewer => Cell* Result* Async* {
    viewer {
      id
      login
      profileName: ProfileName
    }
  }
`)(githubSelectedData);

export const githubViewer = iso(`fn() => SignedInViewer`);
