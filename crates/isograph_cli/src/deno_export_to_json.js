import { pathToFileURL } from 'node:url';

const m = await import(pathToFileURL(Deno.args[0]).href);
const config = m.default ?? m;
Deno.stdout.writeSync(new TextEncoder().encode(JSON.stringify(config)));
