import * as fs from 'fs/promises';
import * as path from 'path';
import type { OutputChannel } from 'vscode';

async function exists(file: string): Promise<boolean> {
  return fs
    .stat(file)
    .then(() => true)
    .catch(() => false);
}

const BINARY = 'isograph_cli';

/** A key is `<process.platform>-<process.arch>`. */
const binaries: ReadonlyMap<string, string> = new Map([
  ['darwin-x64', path.join('macos-x64', BINARY)],
  ['darwin-arm64', path.join('macos-arm64', BINARY)],
  ['linux-x64', path.join('linux-x64', BINARY)],
  ['linux-arm64', path.join('linux-arm64', BINARY)],
  ['win32-x64', path.join('win-x64', `${BINARY}.exe`)],
]);

/** The nearest `node_modules/@isograph/compiler` at or above `directory`. */
async function findIsographCompilerDirectory(
  directory: string,
): Promise<string | null> {
  const compiler = path.join(
    directory,
    'node_modules',
    '@isograph',
    'compiler',
  );
  if (await exists(compiler)) {
    return compiler;
  }
  const parent = path.dirname(directory);
  return parent === directory ? null : findIsographCompilerDirectory(parent);
}

export async function findIsographBinaryWithWarnings(
  outputChannel: OutputChannel,
  rootPath: string,
  pathToIsograph: string | null,
): Promise<string | null> {
  if (pathToIsograph != null) {
    outputChannel.appendLine(
      `Using isograph.pathToIsograph: ${pathToIsograph}`,
    );
    return pathToIsograph;
  }

  outputChannel.appendLine(
    `Searching for @isograph/compiler starting at: ${rootPath}`,
  );
  const compiler = await findIsographCompilerDirectory(rootPath);
  if (compiler == null) {
    outputChannel.appendLine(
      'Could not find @isograph/compiler in node_modules. Set isograph.pathToIsograph to the cargo binary, or install the compiler package.',
    );
    return null;
  }

  const binary = binaries.get(`${process.platform}-${process.arch}`);
  if (binary == null) {
    outputChannel.appendLine(
      `@isograph/compiler does not ship a binary for the architecture: ${process.arch}`,
    );
    return null;
  }

  return path.join(compiler, 'artifacts', binary);
}
