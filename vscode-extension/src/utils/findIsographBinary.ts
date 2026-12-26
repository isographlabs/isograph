import * as fs from 'fs/promises';
import * as path from 'path';
import type { OutputChannel } from 'vscode';

async function exists(file: string): Promise<boolean> {
  return fs
    .stat(file)
    .then(() => true)
    .catch(() => false);
}

const ARTIFACTS = 'artifacts';
const BINARY = 'isograph_cli';

type PlatformBinary =
  | { readonly kind: 'Supported'; readonly relativePath: string }
  | { readonly kind: 'Unsupported' };

function getBinaryPathRelativeToPackage(): PlatformBinary {
  if (process.platform === 'darwin' && process.arch === 'x64') {
    return {
      kind: 'Supported',
      relativePath: path.join(ARTIFACTS, 'macos-x64', BINARY),
    };
  }

  if (process.platform === 'darwin' && process.arch === 'arm64') {
    return {
      kind: 'Supported',
      relativePath: path.join(ARTIFACTS, 'macos-arm64', BINARY),
    };
  }

  if (process.platform === 'linux' && process.arch === 'x64') {
    return {
      kind: 'Supported',
      relativePath: path.join(ARTIFACTS, 'linux-x64', BINARY),
    };
  }

  if (process.platform === 'linux' && process.arch === 'arm64') {
    return {
      kind: 'Supported',
      relativePath: path.join(ARTIFACTS, 'linux-arm64', BINARY),
    };
  }

  if (process.platform === 'win32' && process.arch === 'x64') {
    return {
      kind: 'Supported',
      relativePath: path.join(ARTIFACTS, 'win-x64', `${BINARY}.exe`),
    };
  }

  return { kind: 'Unsupported' };
}

async function findIsographCompilerDirectory(
  rootPath: string,
): Promise<string | null> {
  let currentPath = rootPath;

  // eslint-disable-next-line no-constant-condition
  while (true) {
    const possiblePackagePath = path.join(
      currentPath,
      'node_modules',
      '@isograph',
      'compiler',
    );

    if (await exists(possiblePackagePath)) {
      return possiblePackagePath;
    }

    const nextPath = path.normalize(path.join(currentPath, '..'));
    if (nextPath === currentPath) {
      break;
    }
    currentPath = nextPath;
  }

  return null;
}

type FindCompiler =
  | { readonly kind: 'Found'; readonly path: string }
  | { readonly kind: 'ArchitectureNotSupported' }
  | { readonly kind: 'PackageNotFound' };

async function findIsographCompilerBinary(
  rootPath: string,
): Promise<FindCompiler> {
  const isographCompilerDirectory =
    await findIsographCompilerDirectory(rootPath);

  if (isographCompilerDirectory == null) {
    return { kind: 'PackageNotFound' };
  }

  const platform = getBinaryPathRelativeToPackage();
  if (platform.kind === 'Unsupported') {
    return { kind: 'ArchitectureNotSupported' };
  }

  return {
    kind: 'Found',
    path: path.join(isographCompilerDirectory, platform.relativePath),
  };
}

type IsographCompilerBinary = {
  readonly path: string;
};

export async function findIsographBinaryWithWarnings(
  outputChannel: OutputChannel,
  rootPath: string,
  pathToIsograph: string | null,
): Promise<null | IsographCompilerBinary> {
  if (pathToIsograph != null) {
    outputChannel.appendLine(
      `Using isograph.pathToIsograph: ${pathToIsograph}`,
    );
    return { path: pathToIsograph };
  }

  outputChannel.appendLine(
    `Searching for @isograph/compiler starting at: ${rootPath}`,
  );
  const isographBinaryResult = await findIsographCompilerBinary(rootPath);

  if (isographBinaryResult.kind === 'PackageNotFound') {
    outputChannel.appendLine(
      'Could not find @isograph/compiler in node_modules. Set isograph.pathToIsograph to the cargo binary, or install the compiler package.',
    );
    return null;
  }

  if (isographBinaryResult.kind === 'ArchitectureNotSupported') {
    outputChannel.appendLine(
      `@isograph/compiler does not ship a binary for the architecture: ${process.arch}`,
    );
    return null;
  }

  return { path: isographBinaryResult.path };
}
