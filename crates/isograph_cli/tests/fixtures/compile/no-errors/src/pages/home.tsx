import { iso } from '../__isograph/iso';

export const Environment = iso(`entity Environment`)<{ readonly url: string }>();

export const president = iso(`
  field Root.president(id: PresidentId, token: String @global) to President
`)(({ parameters }) => load(parameters.id));

export const HomePage = iso(`
  field Root.HomePage(id: PresidentId) => {
    president(id) {
      name
    }
  }
`)(({ data }) => data);

export const page = iso(`
  fn(id: PresidentId) => HomePage(id)
`);
