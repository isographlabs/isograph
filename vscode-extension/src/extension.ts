import * as path from 'path';
import type { ExtensionContext } from 'vscode';
import { window, workspace } from 'vscode';
import { getConfig, type Config } from './config';
import type { IsographExtensionContext } from './context';
import { createAndStartLanguageClient } from './languageClient';
import { findIsographBinaryWithWarnings } from './utils/findIsographBinary';

let isographExtensionContext: IsographExtensionContext | null = null;

function workspaceRoot(): string {
  return workspace.workspaceFolders?.[0]?.uri.fsPath ?? process.cwd();
}

export async function activate(extensionContext: ExtensionContext) {
  const config = getConfig();
  const context = await buildIsographExtensionContext(extensionContext, config);

  if (context != null) {
    context.primaryOutputChannel.appendLine(
      'Starting the Isograph extension...',
    );

    const client = await createAndStartLanguageClient(context, config);
    isographExtensionContext = { ...context, client };
  }
}

async function buildIsographExtensionContext(
  extensionContext: ExtensionContext,
  config: Config,
): Promise<Omit<IsographExtensionContext, 'client'> | null> {
  const primaryOutputChannel = window.createOutputChannel('Isograph');
  const lspOutputChannel = window.createOutputChannel('Isograph LSP Logs');

  extensionContext.subscriptions.push(lspOutputChannel);
  extensionContext.subscriptions.push(primaryOutputChannel);

  let rootPath = workspaceRoot();
  if (config.rootDirectory != null) {
    rootPath = path.join(rootPath, config.rootDirectory);
  }

  primaryOutputChannel.appendLine(JSON.stringify(config));
  const binary = await findIsographBinaryWithWarnings(
    primaryOutputChannel,
    rootPath,
    config.pathToIsograph,
  );

  if (binary != null) {
    return {
      extensionContext,
      lspOutputChannel,
      primaryOutputChannel,
      isographBinaryExecutionOptions: {
        rootPath,
        binaryPath: binary.path,
      },
    };
  }

  primaryOutputChannel.appendLine(
    'Stopping execution of the Isograph VSCode extension since we could not find a valid compiler binary.',
  );

  return null;
}

export function deactivate(): Thenable<void> | undefined {
  isographExtensionContext?.primaryOutputChannel.dispose();

  return isographExtensionContext?.client.stop();
}
