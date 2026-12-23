import { pathToFileURL } from 'node:url';

const m = await import(pathToFileURL(Deno.args[0]).href);
const config = m.default ?? m;
let bytes = new TextEncoder().encode(JSON.stringify(config));
while (bytes.length > 0) {
  bytes = bytes.subarray(Deno.stdout.writeSync(bytes));
}
// A timer or an open handle in the config would keep the process running.
Deno.exit(0);
