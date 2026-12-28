import * as path from 'path';
import type { ExtensionContext } from 'vscode';
import { window, workspace } from 'vscode';
import type { LanguageClient } from 'vscode-languageclient/node';
import { getConfig } from './config';
import { createAndStartLanguageClient } from './languageClient';
import { findIsographBinaryWithWarnings } from './utils/findIsographBinary';

let client: LanguageClient | null = null;

function workspaceRoot(): string {
  return workspace.workspaceFolders?.[0]?.uri.fsPath ?? process.cwd();
}

export async function activate(extensionContext: ExtensionContext) {
  const config = getConfig();
  const primaryOutputChannel = window.createOutputChannel('Isograph');
  const lspOutputChannel = window.createOutputChannel('Isograph LSP Logs');
  extensionContext.subscriptions.push(lspOutputChannel, primaryOutputChannel);

  let rootPath = workspaceRoot();
  if (config.rootDirectory != null) {
    rootPath = path.join(rootPath, config.rootDirectory);
  }

  primaryOutputChannel.appendLine(JSON.stringify(config));
  const binaryPath = await findIsographBinaryWithWarnings(
    primaryOutputChannel,
    rootPath,
    config.pathToIsograph,
  );
  if (binaryPath == null) {
    primaryOutputChannel.appendLine(
      'Stopping execution of the Isograph VSCode extension since we could not find a valid compiler binary.',
    );
    return;
  }

  primaryOutputChannel.appendLine('Starting the Isograph extension...');
  client = await createAndStartLanguageClient(
    { primaryOutputChannel, lspOutputChannel, rootPath, binaryPath },
    config,
  );
}

export function deactivate(): Thenable<void> | undefined {
  return client?.stop();
}
