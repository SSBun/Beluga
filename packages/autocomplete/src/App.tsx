import { WindowPosition, Settings } from "@beluga/api-bindings";
import { SETTINGS } from "@beluga/api-bindings-wrappers";
import React, {
  useState,
  useEffect,
  useCallback,
  useRef,
  useMemo,
  MutableRefObject,
} from "react";

import logger from "loglevel";
import { getCWDForFilesAndFolders } from "@beluga/shared/utils";
import * as jsxRuntime from "react/jsx-runtime";
import * as belugaApiBindings from "@beluga/api-bindings";
import { getMaxHeight, getMaxWidth, POPOUT_WIDTH } from "./window";
import { useParseArgumentsEffect } from "./parser/hooks";
import { useProviders } from "./providers";
import { loadHistory } from "./history";
import "./index.css";
import AutoSizedList, { AutoSizedHandleRef } from "./components/AutoSizedList";

import {
  useBelugaKeypress,
  useBelugaAutocomplete,
  useBelugaSettings,
  useBelugaClearCache,
} from "./beluga/hooks";

import { getCommonSuggestionPrefix } from "./suggestions/helpers";

import { useAutocompleteStore } from "./state";
import { Visibility } from "./state/types";
import {
  useAutocompleteKeypressCallback,
  setInterceptKeystrokes,
  Direction,
} from "./hooks/keypress";
import {
  useShake,
  useDynamicResizeObserver,
  useSystemTheme,
} from "./hooks/helpers";

import Suggestion from "./components/Suggestion";
import { RemotePanel, useRemoteFrame } from "./components/RemotePanel";
import Description, { DescriptionPosition } from "./components/Description";
import { setFontFamily, setFontSize, setTheme } from "./beluga/themes";
import { Documentation, commandPath, hasDocumentation, DOC_GAP } from "./components/Documentation";
import { useDocumentationLayout } from "./hooks/documentation";
import { isModernScheme, modernListWidth } from "./modern";
import "./modern.css";
import { useLanguage } from "../../../src/i18n";
import { startInputLease } from "./hooks/inputLease";
import LoadingIcon from "./components/LoadingIcon";

// eslint-disable-next-line @typescript-eslint/ban-ts-comment
// @ts-ignore
window.jsxRuntime = jsxRuntime;
window.React = React;
// eslint-disable-next-line @typescript-eslint/ban-ts-comment
// @ts-ignore
window.belugaApiBindings = belugaApiBindings;

const getIconPath = (cwd: string): string => {
  const { home } = beluga.constants ?? {};
  const path = home && cwd.startsWith("~") ? home + cwd.slice(1) : cwd;
  return path.startsWith("//") ? path.slice(1) : path;
};

function App() {
  const { t } = useLanguage();
  const store = useAutocompleteStore();
  useProviders(store, SETTINGS.DISABLE_HISTORY_LOADING);
  const {
    generatorStates,
    suggestions,
    selectedIndex,
    visibleState,
    terminalState: { buffer, cwd, shellContext },
    parserResult: { searchTerm, currentArg, annotations },
    settings,
    setSettings,
    insertTextForItem,

    fuzzySearchEnabled,
    setUserFuzzySearchEnabled,
    setTerminalState,
  } = store;

  const [snippetError, setSnippetError] = useState("");
  useEffect(() => {
    const show = (event: Event) => setSnippetError((event as CustomEvent<string>).detail);
    window.addEventListener("beluga-snippet-error", show);
    return () => window.removeEventListener("beluga-snippet-error", show);
  }, []);
  useEffect(() => setSnippetError(""), [buffer, selectedIndex, shellContext?.sessionId, visibleState]);
  const [systemTheme] = useSystemTheme();
  const [isShaking, shake] = useShake();
  const [isLoadingSuggestions, setIsLoadingSuggestions] = useState(false);
  const [windowState, setWindowState] = useState({
    isDescriptionSeparate: false,
    isAboveCursor: true,
    descriptionPosition: "unknown" as DescriptionPosition,
  });
  const {
    [SETTINGS.THEME]: theme,
    [SETTINGS.FUZZY_SEARCH]: userFuzzySearch,
    [SETTINGS.FONT_FAMILY]: fontFamily,
    [SETTINGS.FONT_SIZE]: settingsFontSize,
    [SETTINGS.WIDTH]: settingsWidth,
    [SETTINGS.HEIGHT]: settingsHeight,
    [SETTINGS.ALWAYS_SHOW_DESCRIPTION]: alwaysShowDescription,
    [SETTINGS.DEV_MODE_NPM]: devMode,
  } = settings;

  const remoteFrame = useRemoteFrame();
  const modern = isModernScheme(settings[SETTINGS.SCHEME]);
  const [docsCollapsed, setDocsCollapsed] = useState(false);
  const selected = suggestions[selectedIndex];
  const canPreview = settings[SETTINGS.DOCUMENTATION] !== false && !snippetError && hasDocumentation(selected);
  const showDocs = canPreview && !docsCollapsed && visibleState === Visibility.VISIBLE && !isLoadingSuggestions;
  useEffect(() => setDocsCollapsed(false), [visibleState, settings[SETTINGS.DOCUMENTATION], modern]);
  const [baseSize, setSize] = useState({
    fontSize: settingsFontSize as number | undefined,
    maxHeight: getMaxHeight(),
    suggestionWidth: getMaxWidth(),
    // 20 is the default height of a suggestion row. Font size is undefined unless set by user
    // in settings. If not set, row height should default to 20px.
    itemSize: 20,
  });

  const size = useMemo(() => {
    if (!modern) return baseSize;
    const fontSize = baseSize.fontSize ?? 12.8;
    const screenWidth = window.screen.availWidth || 380;
    const widthLimit =
      typeof settingsWidth === "number" && settingsWidth > 0
        ? settingsWidth
        : 380;
    return {
      ...baseSize,
      suggestionWidth: modernListWidth(
        suggestions,
        `${fontSize}px ${typeof fontFamily === "string" && fontFamily ? fontFamily : "Monaco, Hack, monospace"}`,
        Math.min(widthLimit, screenWidth - 16),
        t,
        baseSize.itemSize * 0.75 + 5 + fontSize * 0.375 + 8,
      ),
    };
  }, [modern, baseSize, suggestions, settingsWidth, fontFamily, t]);

  useEffect(() => {
    setSize((oldSize) => ({
      ...oldSize,
      maxHeight: getMaxHeight(),
      suggestionWidth: getMaxWidth(),
    }));
  }, [settingsHeight, settingsWidth]);

  // useEffect(() => {
  //   loadPrivateSpecs(authClient).catch(captureError);
  // }, []);

  const isLoading = isLoadingSuggestions;

  useEffect(() => {
    // Default font-size is 12.8px (0.8em) and default row size is 20px = 12.8 * 1.5625
    // Row height should scale accordingly with font-size
    console.log("settingsFontSize", settingsFontSize);

    const fontSize =
      typeof settingsFontSize === "number" && settingsFontSize > 0
        ? settingsFontSize
        : 12.8;

    setSize((oldSize) => ({
      ...oldSize,
      fontSize,
      itemSize: fontSize * 1.5625,
    }));
  }, [settingsFontSize]);

  // Info passed down to suggestions to render icons and underline.
  const iconPath = useMemo(
    () => getIconPath(getCWDForFilesAndFolders(cwd, searchTerm)),
    [cwd, searchTerm],
  );

  const commonPrefix = useMemo(
    () => getCommonSuggestionPrefix(selectedIndex, suggestions),
    [selectedIndex, suggestions],
  );

  useEffect(() => {
    setWindowState((state) => ({
      isAboveCursor: alwaysShowDescription ? state.isAboveCursor : false,
      isDescriptionSeparate: alwaysShowDescription as boolean,
      descriptionPosition: "unknown",
    }));
  }, [alwaysShowDescription]);

  // Effect hooks into Beluga autocomplete events, parser, async generator results, and keypresses.
  const toggleDescriptionPopout = () => {
    if (modern) return;
    if (canPreview) {
      setDocsCollapsed((collapsed) => !collapsed);
      return;
    }
    setWindowState((state) => ({
      // if we are bringing the description back to the suggestion list, set isAboveCursor to false.
      isAboveCursor: state.isDescriptionSeparate ? false : state.isAboveCursor,
      isDescriptionSeparate: !state.isDescriptionSeparate,
      descriptionPosition: "unknown",
    }));
  };

  const changeSize = useCallback((direction: Direction): void => {
    // --font-size is read from the stylesheet as " 12.8px". We just want the number
    const currentFontSize = window
      .getComputedStyle(document.documentElement)
      .getPropertyValue("--font-size")
      .slice(0, -2)
      .trim();
    // Increase or decrease current size by 10%
    const change = (val: number) =>
      direction === Direction.INCREASE ? val * 1.1 : val / 1.1;

    setSize((oldSize) => ({
      fontSize: change(oldSize.fontSize ?? Number(currentFontSize)),
      itemSize: change(oldSize.itemSize),
      maxHeight: change(oldSize.maxHeight),
      suggestionWidth: change(oldSize.suggestionWidth),
    }));
  }, []);

  const keypressCallback = useAutocompleteKeypressCallback(
    toggleDescriptionPopout,
    shake,
    changeSize,
  );

  useEffect(() => {
    window.globalCWD = "";
    window.globalTerminalSessionId = "";
    window.globalSSHString = "";
  }, []);

  useBelugaAutocomplete(setTerminalState);
  useParseArgumentsEffect(setIsLoadingSuggestions);
  useBelugaSettings(setSettings);
  useBelugaKeypress(keypressCallback);
  useBelugaClearCache();

  useEffect(() => {
    if (window.smartCompletion) return;
    Settings.get(SETTINGS.DISABLE_HISTORY_LOADING)
      .catch(() => undefined)
      .then((res) => {
        if (!JSON.parse(res?.jsonBlob ?? "false")) {
          loadHistory({});
        }
      });
  }, []);

  useEffect(() => {
    let isMostRecentEffect = true;
    if (generatorStates.some(({ loading }) => loading)) {
      setTimeout(() => {
        if (isMostRecentEffect) {
          setIsLoadingSuggestions(true);
        }
      }, 200);
    } else {
      setIsLoadingSuggestions(false);
    }
    return () => {
      isMostRecentEffect = false;
    };
  }, [generatorStates]);

  // Make sure panel dimensions align with our desired dimensions.
  const isHidden = visibleState !== Visibility.VISIBLE;
  const interceptKeystrokes = Boolean(!isHidden && suggestions.length > 0);
  const inputLeaseFlight = useRef({ pending: false });

  useEffect(() => {
    logger.info("Setting intercept keystrokes", {
      suggestions,
      interceptKeystrokes,
    });
    const sessionId = shellContext?.sessionId;
    if (!sessionId) return;
    return startInputLease(
      () =>
        setInterceptKeystrokes(
          interceptKeystrokes,
          suggestions.length > 0,
          sessionId,
        ),
      (error) => logger.warn("Unable to renew completion input lease", error),
      inputLeaseFlight.current,
    );
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [interceptKeystrokes, suggestions.length, shellContext?.sessionId]);
  useEffect(() => {
    setTheme(systemTheme, theme as string);
  }, [theme, systemTheme]);
  useEffect(() => {
    setFontSize(size.fontSize);
  }, [size.fontSize]);
  useEffect(() => {
    setUserFuzzySearchEnabled((userFuzzySearch ?? false) as boolean);
  }, [setUserFuzzySearchEnabled, userFuzzySearch]);
  useEffect(() => {
    setFontFamily(fontFamily as string);
  }, [fontFamily]);
  // Scroll when selectedIndex changes.
  const listRef =
    useRef<AutoSizedHandleRef>() as MutableRefObject<AutoSizedHandleRef>;

  const scrollToItemCallback = useCallback(() => {
    logger.info("Scrolling to", { selectedIndex });
    listRef.current?.scrollToItem(selectedIndex);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [selectedIndex, windowState.descriptionPosition]);

  const { position: docPosition, stacked, listWidth, docWidth, docHeight, anchorX } =
    useDocumentationLayout(showDocs, size.suggestionWidth, size.maxHeight, buffer, shellContext?.sessionId);
  useEffect(() => {
    let isMostRecentEffect = true;

    if (
      !showDocs && !modern &&
      (windowState.isDescriptionSeparate ||
        Boolean(suggestions[selectedIndex]?.previewComponent))
    ) {
      WindowPosition.isValidFrame({
        height: size.maxHeight,
        width: size.suggestionWidth + POPOUT_WIDTH,
        anchorX: 0,
      })
        .then(({ isAbove, isClipped }) => {
          if (isMostRecentEffect) {
            setWindowState((state) =>
              state.isDescriptionSeparate ||
              Boolean(suggestions[selectedIndex]?.previewComponent)
                ? {
                    ...state,
                    descriptionPosition: isClipped ? "left" : "right",
                    isAboveCursor: isAbove ?? false,
                    previewPosition: isClipped ? "left" : "right",
                  }
                : state,
            );
          }
        })
        .catch((err) => {
          logger.error("Error checking window position", { err });
        });
    }

    return () => {
      isMostRecentEffect = false;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [
    showDocs,
    modern,
    size.suggestionWidth,
    size.maxHeight,
    buffer,
    windowState.isDescriptionSeparate,
    // eslint-disable-next-line react-hooks/exhaustive-deps
    suggestions[selectedIndex]?.previewComponent,
  ]);

  const hasSpecialArgDescription =
    suggestions.length === 0 &&
    Boolean(currentArg?.name || currentArg?.description);

  const onResize: (size: { height?: number; width?: number }) => void =
    useCallback(
      ({ height, width }) => {
        const onLeft =
          !modern &&
          !hasSpecialArgDescription &&
          windowState.descriptionPosition === "left";

        const frame = {
          height: isHidden ? 1 : height || 1,
          width: isHidden ? 1 : width || 1,
          anchorX: showDocs ? anchorX : onLeft ? -POPOUT_WIDTH : 0,
          offsetFromBaseline: -3,
        };
        logger.debug("Setting window position", { frame });
        WindowPosition.setFrame(frame)
          .then(({ isClipped, isAbove }) => {
            if (showDocs) {
              setWindowState((state) => state.isAboveCursor === !!isAbove ? state : { ...state, isAboveCursor: !!isAbove });
              return;
            }
            setWindowState((state) =>
              !modern &&
              (state.isDescriptionSeparate ||
                devMode ||
                Boolean(suggestions[selectedIndex]?.previewComponent))
                ? {
                    ...state,
                    descriptionPosition: isClipped ? "left" : "right",
                    isAboveCursor: isAbove ?? false,
                    previewPosition: isClipped ? "left" : "right",
                  }
                : state,
            );
          })
          .catch((err) => {
            logger.debug("Unable to set window position", { err });
          });
      },
      // eslint-disable-next-line react-hooks/exhaustive-deps
      [
        showDocs,
        anchorX,
        modern,
        windowState.descriptionPosition,
        hasSpecialArgDescription,
        isHidden,
        // eslint-disable-next-line react-hooks/exhaustive-deps
        suggestions[selectedIndex]?.previewComponent,
      ],
    );

  const { ref: autocompleteWindowRef } = useDynamicResizeObserver({ onResize });

  if (remoteFrame) return <RemotePanel frame={remoteFrame} modern={modern} />;
  if (isHidden) {
    return <div ref={autocompleteWindowRef} id="autocompleteWindow" />;
  }

  const hasSuggestions = suggestions.length > 0;

  const descriptionPosition =
    !modern && hasSuggestions && windowState.isDescriptionSeparate
      ? windowState.descriptionPosition
      : "unknown";

  const preview = showDocs && (
    <Documentation item={selected} path={commandPath(annotations)} position={docPosition}
      width={docWidth} maxHeight={docHeight} />
  );
  const description = showDocs ? null : (
    <Description
      modern={modern}
      currentArg={currentArg}
      hasSuggestions={hasSuggestions}
      selectedItem={snippetError ? {...suggestions[selectedIndex], description: snippetError} : suggestions[selectedIndex]}
      shouldShowHint={!isLoading && !alwaysShowDescription}
      position={descriptionPosition}
      height={size.itemSize}
    />
  );

  const hasBottomDescription =
    descriptionPosition === "unknown" && description !== null;
  const listClasses = [
    "rounded",
    isShaking && "shake",
    hasBottomDescription && "rounded-b-none",
  ];

  const devModeWarning: React.ReactNode = devMode ? (
    <div
      style={{
        width: size.suggestionWidth - 20,
      }}
      className="m-1 space-y-1.5 rounded bg-amber-500 px-2.5 py-2 text-black"
    >
      <div className="text-base font-bold">{t("developerMode")}</div>
      <div className="text-sm">
        {t("devSpecs")}
      </div>
      <div className="ml-2 flex flex-col gap-1 text-xs">
        <div>
          •{" "}
          <code className="rounded-sm bg-zinc-700 p-0.5 text-zinc-200">
            Ctrl + C
          </code>{" "}
          {t("devProcess")}
        </div>
        <div>
          {"• "}
          <button
            type="button"
            className="text-xs underline"
            onClick={() => {
              Settings.set("autocomplete.developerModeNPM", false);
            }}
          >
            {t("devDisable")}
          </button>
        </div>
      </div>
    </div>
  ) : null;

  let contents: React.ReactNode;

  if (isLoading) {
    contents = <LoadingIcon />;
  } else {
    contents = (
      <>
        {windowState.isAboveCursor && devModeWarning}
        <div className={`flex ${stacked ? "flex-col" : "flex-row"} p-1`}
          style={{ gap: DOC_GAP, alignItems: windowState.isAboveCursor && !stacked ? "flex-end" : "flex-start" }}>
          {docPosition === "left" && preview}
          {descriptionPosition === "left" && description}
          <div
            className="bg-main-bg relative flex flex-none flex-col items-stretch overflow-hidden rounded shadow-[0px_0px_3px_0px_rgb(85,_85,_85)]"
            style={
              hasSuggestions
                ? {
                    width: listWidth,
                    height: stacked ? undefined : "100%",
                    alignSelf: windowState.isAboveCursor && !stacked
                      ? "flex-end"
                      : "flex-start",
                    maxHeight: size.maxHeight,
                  }
                : {}
            }
          >
            <AutoSizedList
              className={listClasses.filter((x) => !!x).join(" ")}
              onResize={scrollToItemCallback}
              ref={listRef}
              itemSize={size.itemSize}
              width="100%"
              itemCount={Math.round(suggestions.length)}
            >
              {({ index, style }) => (
                <Suggestion
                  modern={modern}
                  style={style}
                  suggestion={suggestions[index]}
                  commonPrefix={commonPrefix || ""}
                  onClick={insertTextForItem}
                  isActive={selectedIndex === index}
                  searchTerm={searchTerm}
                  fuzzySearchEnabled={fuzzySearchEnabled}
                  iconPath={iconPath}
                  iconSize={size.itemSize * 0.75}
                />
              )}
            </AutoSizedList>
            <div className="scrollbar-none flex flex-shrink-0 flex-row">
              {descriptionPosition === "unknown" && description}
              {isLoading && (
                <LoadingIcon
                  className={
                    hasSuggestions
                      ? "left-[2px] [&>*]:top-[calc(50%-5px)]"
                      : "left-[2px] [&>*]:top-[calc(50%-3px)]"
                  }
                />
              )}
            </div>
          </div>
          {descriptionPosition === "right" && description}
          {docPosition !== "left" && preview}
        </div>
        {!windowState.isAboveCursor && devModeWarning}
      </>
    );
  }

  return (
    <div
      ref={autocompleteWindowRef}
      id="autocompleteWindow"
      className={`relative flex flex-col overflow-hidden ${modern ? "autocomplete-modern" : ""}`}
    >
      {contents}
    </div>
  );
}

export default App;
