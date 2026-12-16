import React, { useEffect, useRef } from "react";
import { shallow } from "zustand/shallow";
import { parseArguments } from "@beluga/autocomplete-parser";
import { useAutocompleteStore } from "../state";
import { shellContextSelector } from "../state/generators";

function usePrevious<T>(value: T) {
  const ref = useRef<T>(value);

  useEffect(() => {
    ref.current = value;
  }, [value]);

  return ref.current;
}

export const useParseArgumentsEffect = (
  setLoading: React.Dispatch<React.SetStateAction<boolean>>,
) => {
  const setParserResult = useAutocompleteStore(
    (state) => state.setParserResult,
  );
  const command = useAutocompleteStore((state) => state.command);
  const onError = useAutocompleteStore((state) => state.error);
  const setVisibleState = useAutocompleteStore(
    (state) => state.setVisibleState,
  );
  const context = useAutocompleteStore(shellContextSelector, shallow);

  const change = useAutocompleteStore((state) => state.terminalState.bufferChange);
  const [helpRevision, setHelpRevision] = React.useState(0);
  useEffect(() => {
    const refresh = () => setHelpRevision((value) => value + 1);
    window.addEventListener("beluga-help-changed", refresh);
    return () => window.removeEventListener("beluga-help-changed", refresh);
  }, []);
  const oldCommand = usePrevious(command);

  useEffect(() => {
    let isMostRecentEffect = true;

    const tokens = command?.tokens || [];
    const oldTokens = oldCommand?.tokens || [];

    setLoading(true);
    // Only run if we didn't error in bash parser.
    parseArguments(command, context)
      .then((result) => {
        if (!isMostRecentEffect) return;
        setLoading(false);

        const hasBackspacedToNewToken =
          change !== "restored" &&
          tokens.length > 0 &&
          tokens.length < oldTokens.length &&
          oldTokens[tokens.length - 1].text === tokens[tokens.length - 1].text;

        setParserResult(result, hasBackspacedToNewToken, change === "large");
      })
      .catch((err) => {
        if (!isMostRecentEffect) return;
        setLoading(false);
        onError(err);
      });

    return () => {
      isMostRecentEffect = false;
    };
  }, [command, change, helpRevision, setParserResult, onError, context, setVisibleState]);
};
