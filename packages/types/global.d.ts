declare global {
  namespace beluga {
    const constants:
      | {
          codewhisperer: boolean;
          version: string;
          cli?: string;
          bundlePath?: string;
          remote?: string;
          home?: string;
          appConfigDir?: string;
          appDataDir?: string;
          backupsDir?: string;
          logsDir?: string;
          user?: string;
          defaultPath?: string;
          themesFolder?: string;
          themes?: string[];
          os?: string;
          arch?: string;
          env?: Record<string, string>;
          macosVersion?: string;
          // TODO: add actual types
          linux?: unknown;
          midway?: boolean;
        }
      | undefined;
    let settings: Record<string, unknown>;
    const positioning: {
      isValidFrame: (
        frame: Frame,
        callback?: (isValid: string) => void,
      ) => void;
      setFrame: (frame: Frame, callback?: () => void) => void;
    };
    let __inited__: boolean;
    // App hooks.
    function autocomplete(
      str: string,
      cursorLocation: number,
      windowID: string,
      tty: string,
      cwd: string,
      processUserIsIn: string,
      sshContextString: string,
    ): void;
  }
  interface BelugaHelpNode {
    flags: { name: string[]; description: string; value: string | null; equals: boolean }[];
    commands: (BelugaHelpNode & { name: string; description: string })[];
  }
  interface Window {
    belugaExtensionScopes?: [string, string, BelugaHelpNode][];
    belugaHelp?: { revision: number; commands: Map<string, BelugaHelpNode> };
    belugaExamples?: (page: string) => Promise<[string, string, string[]][]>;
    belugaCopyExample?: (page: string, index: number) => Promise<void>;
    belugaManual?: (page: string, option: string | null) => Promise<string | null>;
    belugaLoadSpec?: (path: string) => Promise<string>;
    globalTerminalSessionId: string | undefined;
    globalCWD: string;
    globalSSHString: string | undefined;
    logger: unknown;
    resetCaches?: () => void;
    listCache?: () => void;
  }

  const __APP_VERSION__: string;
}

export {};
