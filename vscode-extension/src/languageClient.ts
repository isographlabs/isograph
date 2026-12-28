import * as path from 'path';
import type { OutputChannel } from 'vscode';
import type { LanguageClientOptions } from 'vscode-languageclient';
import { RevealOutputChannelOn } from 'vscode-languageclient';
import type { ServerOptions } from 'vscode-languageclient/node';
import { LanguageClient } from 'vscode-languageclient/node';
import type { Config } from './config';

export async function createAndStartLanguageClient(
  {
    primaryOutputChannel,
    lspOutputChannel,
    rootPath,
    binaryPath,
  }: {
    readonly primaryOutputChannel: OutputChannel;
    readonly lspOutputChannel: OutputChannel;
    readonly rootPath: string;
    readonly binaryPath: string;
  },
  config: Config,
): Promise<LanguageClient> {
  primaryOutputChannel.appendLine(`Using isograph binary: ${binaryPath}`);

  const args = ['lsp'];

  if (config.pathToConfig != null) {
    args.push('--config');
    args.push(config.pathToConfig);
  }

  const serverOptions: ServerOptions = {
    options: {
      cwd: rootPath,
    },
    command: path.resolve(rootPath, binaryPath),
    args,
  };

  const clientOptions: LanguageClientOptions = {
    documentSelector: [
      { scheme: 'file', language: 'javascript' },
      { scheme: 'file', language: 'typescript' },
      { scheme: 'file', language: 'typescriptreact' },
      { scheme: 'file', language: 'javascriptreact' },
      { scheme: 'file', language: 'markdown' },
      { scheme: 'file', language: 'isograph' },
    ],
    outputChannel: lspOutputChannel,
    revealOutputChannelOn: RevealOutputChannelOn.Never,
    // `isograph lsp` already starts a crashed daemon again several times
    // before it exits. Each restart here repeats all of those attempts.
    connectionOptions: { maxRestartCount: 1 },
    middleware: config.autoformatIsoLiterals
      ? undefined
      : {
          willSaveWaitUntil: () => Promise.resolve([]),
        },
  };

  const client = new LanguageClient(
    'IsographLanguageClient',
    'Isograph Language Client',
    serverOptions,
    clientOptions,
  );

  primaryOutputChannel.appendLine(
    `Starting the Isograph Language Server with these options: ${JSON.stringify(
      serverOptions,
    )}`,
  );

  await client.start();
  return client;
}
