import { readdirSync, readFileSync } from 'node:fs';
import { inspect } from 'node:util';
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { parse, print } from 'graphql';
import { expect, test } from 'vitest';
import {
  createServer,
  createStore,
  fixtures,
  loadableFolder,
  loadFn,
  loadServer,
  type Server,
  show,
  unhandledRejections,
} from './fixture';

const cases = readdirSync(fixtures).filter(
  (name) =>
    name.startsWith('graphql-') &&
    readFileSync(`${fixtures}${name}/compile.expected`, 'utf8') ===
      '0 errors\n',
);

test.each(cases)('%s', async (fixture) => {
  const server = await loadServer(fixture);
  const fns = Object.keys(server.args).filter((fn) => fn.startsWith('fn'));
  const folders = readdirSync(`${fixtures}${fixture}/__isograph/loadables`);
  expect(fns.map(loadableFolder).sort()).toEqual(folders.sort());
  const runs: Array<string> = [];
  const errors = await unhandledRejections(async () => {
    for (const fn of fns) {
      runs.push(await run(fixture, server, fn));
    }
  });
  if (errors.length > 0) {
    runs.push(`# Errors that nothing handles\n\n${text(errors.map(String))}\n`);
  }
  await expect(runs.join('\n\n')).toMatchFileSnapshot(
    `${fixtures}${fixture}/run.expected`,
  );
});

const text = (value: unknown) =>
  inspect(value, { depth: Infinity, breakLength: 80 });

async function run(fixture: string, { rootValue, args }: Server, fn: string) {
  const call = await loadFn(fixture, fn);
  const fetch = createServer(fixture, rootValue);
  const { graphqlStore, contents } = await createStore(fixture);

  async function open() {
    const requests: Array<string> = [];
    const responses: Array<Promise<unknown>> = [];
    const graphqlFetch: typeof fetch = (source, variables) => {
      const response = fetch(source, variables);
      const index = requests.push('');
      responses.push(
        response.then((body) => {
          requests[index - 1] =
            `Request ${index}:\n${print(parse(source))}\nVariables: ${text(variables)}\nResponse: ${text(body)}`;
        }),
      );
      return response;
    };
    const allResponses = async () => {
      await Promise.all(responses);
      await new Promise((resolve) => setTimeout(resolve));
    };

    const [page, dispose] = call(
      { graphqlStore, graphqlFetch },
      ...(args[fn] ?? []),
    );
    const withoutCalls = () => text(show(page, () => '…'));
    const before = withoutCalls();
    await allResponses();

    const calls = new Map<Function, { readonly value: unknown }>();
    let next: readonly [string, Function] | null = null;
    const showFn = (key: string, fn: Function) => {
      const call = calls.get(fn);
      if (call == null) {
        next ??= [key, fn];
        return fn;
      }
      return { ...call, value: show(call.value, showFn) };
    };
    let after = show(page, showFn);
    while (next != null) {
      const [key, fn]: readonly [string, Function] = next;
      const sent = requests.length;
      const [value] = fn(...(args[key] ?? [])) as ItemCleanupPair<unknown>;
      const call = {
        ...(args[key] == null ? {} : { args: args[key] }),
        requests: requests.slice(sent).map((_, index) => sent + index + 1),
        value,
      };
      calls.set(fn, call);
      await allResponses();
      next = null;
      after = show(page, showFn);
    }
    const pageWithoutCalls = withoutCalls();
    dispose();
    return {
      requests: requests.length === 0 ? 'No request.' : requests.join('\n\n'),
      before,
      pageWithoutCalls,
      store: text(contents()),
      page: text(after),
    };
  }

  const first = await open();
  const second = await open();
  const unlessEqual = (second: string, first: string) =>
    second === first ? 'as after the first call' : second;
  return `# ${fn}

Arguments: ${text(args[fn])}

## The first call

${first.requests}

Store: ${first.store}

Page: ${first.page}

## The second call

${second.requests === first.requests ? 'Requests: as in the first call' : second.requests}

Page before the response: ${unlessEqual(second.before, first.pageWithoutCalls)}

Store: ${unlessEqual(second.store, first.store)}

Page: ${unlessEqual(second.page, first.page)}
`;
}
