'use strict';

const { spawnSync } = require('child_process');
const fs = require('fs');
const path = require('path');

/**
 * @typedef {Object} Executor
 * @property {string} program
 * @property {ReadonlyArray<string>} args
 */

/** @param {string} name */
function readScript(name) {
  return fs.readFileSync(path.join(__dirname, name), 'utf8');
}

/** @param {string} program */
function isOnPath(program) {
  return spawnSync(program, ['--version']).error == null;
}

/**
 * The nearest installed `tsx` at or above `directory`.
 * @param {string} directory
 * @returns {string | null}
 */
function findTsx(directory) {
  const tsx = path.join(directory, 'node_modules/tsx/dist/cli.mjs');
  if (fs.existsSync(tsx)) {
    return tsx;
  }
  const parent = path.dirname(directory);
  return parent === directory ? null : findTsx(parent);
}

/**
 * The first installed program, in the order in which the compiler tries them.
 * No package manager runs `tsx`, because it could download it.
 * @param {string} directory
 * @returns {Executor | undefined}
 */
function findExecutor(directory) {
  const evaluate = ['-e', readScript('export_to_json.js')];
  const tsx = findTsx(directory);
  /** @type {ReadonlyArray<Executor>} */
  const executors = [
    { program: 'bun', args: evaluate },
    {
      program: 'deno',
      args: ['eval', readScript('deno_export_to_json.js')],
    },
    { program: 'node', args: tsx == null ? evaluate : [tsx, ...evaluate] },
  ];
  return executors.find(({ program }) => isOnPath(program));
}

/**
 * Evaluates a `.js` or `.ts` config in another process, as the compiler does.
 * A Babel plugin cannot wait for the `import` of an ES module.
 * @param {string} filepath
 * @returns {Record<string, unknown>}
 */
module.exports = function loadScriptConfig(filepath) {
  const directory = path.dirname(filepath);
  const executor = findExecutor(directory);
  if (executor == null) {
    throw new Error(`Loading ${filepath} requires bun, deno, or node.`);
  }
  const { program, args } = executor;
  const { error, status, stdout, stderr } = spawnSync(
    program,
    [...args, '--', filepath],
    { cwd: directory, encoding: 'utf8' },
  );
  if (error != null) {
    throw error;
  }
  if (status !== 0) {
    throw new Error(`${program} failed on ${filepath}: ${stderr}`);
  }
  try {
    return JSON.parse(stdout);
  } catch (cause) {
    throw new Error(`${filepath}: The config is not valid: ${String(cause)}`, {
      cause,
    });
  }
};
