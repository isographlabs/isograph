import type { ConfigurationScope } from 'vscode';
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

export function getConfig(scope?: ConfigurationScope): Config {
  const configuration = workspace.getConfiguration('isograph', scope);
  return {
    rootDirectory: stringOrNull(configuration.get('rootDirectory')),
    pathToIsograph: stringOrNull(configuration.get('pathToIsograph')),
    pathToConfig: stringOrNull(configuration.get('pathToConfig')),
    autoformatIsoLiterals: configuration.get('autoformatIsoLiterals') !== false,
  };
}
