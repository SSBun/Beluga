import { Suggestion } from "@beluga/shared/internal";
import { ArgumentParserResult } from "@beluga/autocomplete-parser";
import { Command } from "@beluga/shell-parser";
import { SettingsMap } from "@beluga/api-bindings-wrappers";
import { TerminalState } from "../beluga/hooks";
import { GeneratorState } from "../generators/helpers";

export enum Visibility {
  VISIBLE = "visible",
  // Can happen in several cases:
  // 1. We've just inserted text
  // 2. User has backspaced to new token
  // 3. A large buffer change (scrolling through history, or pasting text)
  // 4. An error occurs
  HIDDEN_UNTIL_KEYPRESS = "hidden_until_keypress",
  // Ignore delayed results until the user edits the buffer or changes sessions.
  DISMISSED = "dismissed",
  // Wait for an explicit show action, e.g. in onlyShowOnTab mode.
  HIDDEN_UNTIL_SHOWN = "hidden_until_shown",
  // User inserted full suggestion. Wait until text is rendered, then hide
  // until keypress (2 state updates).
  HIDDEN_BY_INSERTION = "insertion",
}

type AutocompleteActions = {
  setParserResult: (
    parserResult: ArgumentParserResult,
    hasBackspacedToNewToken: boolean,
    largeBufferChange: boolean,
  ) => void;
  error: (error: string) => void;
  setVisibleState: (visibleState: Visibility) => void;
  scroll: (index: number, visibleState: Visibility) => void;
  setTerminalState: React.Dispatch<React.SetStateAction<TerminalState>>;
  updateVisibilityPostInsert: (
    suggestion: Suggestion,
    isFullCompletion: boolean,
  ) => void;
  insertTextForItem: (item: Suggestion, execute?: boolean) => void;
  insertCommonPrefix: () => void;
  setHistoryModeEnabled: React.Dispatch<React.SetStateAction<boolean>>;
  setUserFuzzySearchEnabled: React.Dispatch<React.SetStateAction<boolean>>;
  setSettings: React.Dispatch<React.SetStateAction<SettingsMap>>;
};

export type AutocompleteState = {
  providerBatches: import("../providers").Batch[];
  setProviderBatches: (batches: import("../providers").Batch[]) => void;
  terminalState: TerminalState;
  parserResult: ArgumentParserResult;
  generatorStates: GeneratorState[];
  command: Command | null;

  visibleState: Visibility;
  lastInsertedSuggestion: Suggestion | null;
  justInserted: boolean;

  suggestions: Suggestion[];
  selectedIndex: number;
  hasChangedIndex: boolean;

  historyModeEnabled: boolean;
  /**
   * Store the user preference about fuzzy search
   */
  userFuzzySearchEnabled: boolean;
  /**
   * Sometimes we override fuzzy search user
   * preference so we also store the "real" current state of fuzzy search
   */
  fuzzySearchEnabled: boolean;
  settings: SettingsMap;
} & AutocompleteActions;

export declare type NamedSetState<T> = {
  (
    name: string,
    partial: Partial<T> | ((s: T) => Partial<T>),
    replace?: boolean,
  ): void;
};
