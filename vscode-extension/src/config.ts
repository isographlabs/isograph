import { workspace } from 'vscode';

export type Config = {
  readonly rootDirectory: string | null;
  readonly pathToIsograph: string | null;
  readonly pathToConfig: string | null;
  readonly autoformatIsoLiterals: boolean;
};

function stringOrNull(value: unknown): string | null {
  return typeof value === 'string' ? value : null;
}

export function getConfig(): Config {
  const configuration = workspace.getConfiguration('isograph');
  return {
    rootDirectory: stringOrNull(configuration.get('rootDirectory')),
    pathToIsograph: stringOrNull(configuration.get('pathToIsograph')),
    pathToConfig: stringOrNull(configuration.get('pathToConfig')),
    autoformatIsoLiterals: configuration.get('autoformatIsoLiterals') !== false,
  };
}
