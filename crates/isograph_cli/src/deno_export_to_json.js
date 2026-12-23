import { pathToFileURL } from 'node:url';

const m = await import(pathToFileURL(Deno.args[0]).href);
const config = m.default ?? m;
Deno.stdout.writeSync(new TextEncoder().encode(JSON.stringify(config)));
// A timer or an open handle in the config would keep the process running.
Deno.exit(0);
