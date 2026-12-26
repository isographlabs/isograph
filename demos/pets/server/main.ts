import { createServer } from 'node:http';
import { createYoga } from 'graphql-yoga';
import { createPetsSchema } from './schema.ts';

const port = 4100;
// Without a delay, a page on the same computer never shows a loading state.
const delayInMilliseconds = 300;

const yoga = createYoga({ schema: createPetsSchema() });

createServer((request, response) => {
  setTimeout(() => yoga(request, response), delayInMilliseconds);
}).listen(port, 'localhost', () => {
  console.info(`The server runs at http://localhost:${port}/graphql`);
});
