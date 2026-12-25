'use strict';

const fs = require('fs');
const path = require('path');

/**
 * @typedef {{ readonly start: number, readonly end: number }} Range
 * @typedef {| { readonly kind: 'Undefined' }
 *   | { readonly kind: 'NoStatement' }
 *   | { readonly kind: 'Argument' }
 *   | { readonly kind: 'Identity' }
 *   | { readonly kind: 'Loadable', readonly value: string }
 * } Replacement
 * @typedef {{ readonly call: Range, readonly replacement: Replacement }} ReplacedCall
 * @typedef {| { readonly kind: 'Replacements', readonly value: ReadonlyArray<ReplacedCall> }
 *   | { readonly kind: 'Mistake' | 'SyntaxError', readonly value: { readonly range: Range, readonly message: string } }
 *   | { readonly kind: 'InvalidConfig', readonly value: string }
 * } CompiledFile
 * @typedef {{ readonly filename: string, readonly root: string, readonly config: string }} PluginFile
 * @typedef {{
 *   readonly memory: WebAssembly.Memory,
 *   readonly allocate: (length: number) => number,
 *   readonly free: (text: bigint) => void,
 *   readonly compile: (...texts: ReadonlyArray<bigint>) => bigint,
 *   readonly compile_after_panic: (...texts: ReadonlyArray<bigint>) => bigint,
 * }} Exports The functions of `crates/babel_isograph_plugin/src/exports.rs`.
 */

const wasmFile = path.join(__dirname, 'babel_isograph_plugin.wasm');
if (!fs.existsSync(wasmFile)) {
  throw new Error(
    `${wasmFile} does not exist. In the repository of Isograph, \`pnpm --filter @isograph/babel-plugin build\` creates it.`,
  );
}
const module_ = new WebAssembly.Module(fs.readFileSync(wasmFile));
const encoder = new TextEncoder();
const decoder = new TextDecoder();

/** @type {Exports | null} */
let running = null;

/**
 * A new instance costs milliseconds, so every file uses the same one until a
 * panic leaves its memory in an unknown state.
 * @param {'compile' | 'compile_after_panic'} name
 * @param {ReadonlyArray<string>} texts
 * @returns {CompiledFile}
 */
function call(name, texts) {
  const wasm =
    running ??
    /** @type {Exports} */ (
      /** @type {unknown} */ (new WebAssembly.Instance(module_).exports)
    );
  running = null;
  const passed = texts.map((text) => {
    const bytes = encoder.encode(text);
    const start = wasm.allocate(bytes.length) >>> 0;
    new Uint8Array(wasm.memory.buffer).set(bytes, start);
    return (BigInt(start) << 32n) | BigInt(bytes.length);
  });
  const result = BigInt.asUintN(64, wasm[name](...passed));
  const start = Number(result >> 32n);
  const length = Number(result & 0xffffffffn);
  const json = decoder.decode(
    new Uint8Array(wasm.memory.buffer, start, length),
  );
  wasm.free(result);
  running = wasm;
  return JSON.parse(json);
}

/**
 * @param {PluginFile} file
 * @param {string} text the source text of the file
 */
module.exports = function compileFile(file, text) {
  try {
    return call('compile', [file.filename, file.root, file.config, text]);
  } catch (error) {
    if (
      error instanceof WebAssembly.RuntimeError ||
      error instanceof RangeError
    ) {
      return call('compile_after_panic', [text]);
    }
    throw error;
  }
};
