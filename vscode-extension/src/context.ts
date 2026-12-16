import type { ExtensionContext, OutputChannel } from 'vscode';
import type { LanguageClient } from 'vscode-languageclient/node';

export type IsographExtensionContext = {
  readonly client: LanguageClient;
  readonly lspOutputChannel: OutputChannel;
  readonly extensionContext: ExtensionContext;
  readonly primaryOutputChannel: OutputChannel;
  readonly isographBinaryExecutionOptions: {
    readonly rootPath: string;
    readonly binaryPath: string;
  };
};
