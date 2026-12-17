import React, { useEffect } from "react";
import {
  EditBufferNotifications,
  Event,
  Keybindings,
  Settings,
  Shell,
  Types,
} from "@beluga/api-bindings";
import { AliasMap } from "@beluga/shell-parser";
import { SettingsMap, updateSettings } from "@beluga/api-bindings-wrappers";
import { clearSpecIndex } from "@beluga/autocomplete-parser";
import { updateSelectSuggestionKeybindings } from "../actions";
import { classifyBufferChange, type BufferChange } from "./buffer-change";
import { generatorCache } from "../generators/helpers";

// TODO: expose Subscription type from API binding library
type Unwrap<T> = T extends Promise<infer U> ? U : T;
type Subscription = Unwrap<
  NonNullable<ReturnType<(typeof EditBufferNotifications)["subscribe"]>>
>;

export type TerminalState = {
  buffer: string;
  bufferChange?: BufferChange;
  cursorLocation: number;
  cwd: string | null;
  processUserIsIn: string | null;
  sshContextString: string | null;
  aliases: AliasMap;
  environmentVariables: Record<string, string>;
  shellContext?: Types.ShellContext | undefined;
};

export const initialTerminalState: TerminalState = {
  buffer: "",
  cursorLocation: 0,
  cwd: null,
  processUserIsIn: null,
  sshContextString: null,
  aliases: {},
  environmentVariables: {},
  shellContext: undefined,
};

export const useBelugaSubscriptionEffect = (
  getSubscription: () => Promise<Subscription> | undefined,
  deps?: React.DependencyList,
  onReady?: () => void,
) => {
  useEffect(() => {
    let unsubscribe: () => void;
    let isStale = false;
    // if the component is unmounted before the subscription is awaited we
    // unsubscribe from the event
    getSubscription()?.then((result) => {
      unsubscribe = result.unsubscribe;
      if (isStale) unsubscribe();
      else onReady?.();
    });
    return () => {
      if (unsubscribe) unsubscribe();
      isStale = true;
    };
  }, deps);
};

export const useBelugaSettings = (
  setSettings: React.Dispatch<React.SetStateAction<Record<string, unknown>>>,
) => {
  useEffect(() => {
    let active = true;
    let revision = 0;
    let unsubscribe: (() => void) | undefined;
    const apply = (settings: SettingsMap) => {
      if (!active) return;
      setSettings(settings);
      updateSettings(settings);
      updateSelectSuggestionKeybindings(settings);
    };
    // Subscribe before reading, and never replace a newer notification with a stale read.
    void Settings.didChange
      .subscribe((notification) => {
        ++revision;
        try {
          apply(JSON.parse(notification.jsonBlob ?? "{}"));
        } catch (cause) {
          console.error("Invalid completion settings", cause);
        }
        return { unsubscribe: false };
      })
      ?.then(async (subscription) => {
        unsubscribe = subscription.unsubscribe;
        if (!active) {
          unsubscribe();
          return;
        }
        const current = revision;
        const settings = await Settings.current();
        if (active && revision === current) apply(settings);
      })
      .catch((cause) =>
        console.error("Unable to load completion settings", cause),
      );
    return () => {
      active = false;
      unsubscribe?.();
    };
  }, [setSettings]);
};

export const useBelugaKeypress = (
  keypressCallback: Parameters<typeof Keybindings.pressed>[0],
) => {
  useBelugaSubscriptionEffect(
    () => Keybindings.pressed(keypressCallback),
    [keypressCallback],
  );
};

export const useBelugaAutocomplete = (
  setTerminalState: React.Dispatch<React.SetStateAction<TerminalState>>,
) => {
  useBelugaSubscriptionEffect(
    () =>
      EditBufferNotifications.subscribe((notification) => {
        const buffer = notification.buffer ?? "";
        const cursorLocation = notification.cursor ?? buffer.length;

        const cwd = notification.context?.currentWorkingDirectory ?? null;
        const shellContext = notification.context;
        setTerminalState((terminalState) => ({
          ...terminalState,
          buffer,
          bufferChange: classifyBufferChange(
            terminalState.buffer,
            buffer,
            notification.restored,
            terminalState.bufferChange,
            notification.typedEcho,
          ),
          cursorLocation,
          cwd,
          shellContext,
        }));
        return { unsubscribe: false };
      }),
    [],
    () => window.dispatchEvent(new CustomEvent("beluga:buffer-ready")),
  );

  useBelugaSubscriptionEffect(
    () =>
      Shell.processDidChange.subscribe((notification) => {
        const { newProcess } = notification;
        setTerminalState((terminalState) => ({
          ...terminalState,
          processUserIsIn: newProcess?.executable ?? null,
          cwd: newProcess?.directory ?? null,
        }));
        return { unsubscribe: false };
      }),
    [],
  );
};

export const useBelugaClearCache = () => {
  useBelugaSubscriptionEffect(() =>
    Event.subscribe("clear-cache", () => {
      console.log("clearing cache");
      window.resetCaches?.();
      generatorCache.clear();
      clearSpecIndex();
      return { unsubscribe: false };
    }),
  );
};
