import React from "react";
import logger from "loglevel";
import ReactDOM from "react-dom/client";
import { State } from "@beluga/api-bindings-wrappers";
import { preloadSpecs } from "@beluga/autocomplete-parser";
import { LanguageProvider } from "../../../src/i18n";
import App from "./App";
import ErrorBoundary from "./components/ErrorBoundary";

State.watch();

// Reload autocomplete every 24 hours
setTimeout(
  () => {
    window.location.reload();
  },
  1000 * 60 * 60 * 24,
);

window.onerror = (message, source, lineno, colno, error) => {
  logger.error(error ?? new Error(`${source}:${lineno}:${colno}: ${message}`));
};

window.globalCWD = "";
window.globalSSHString = "";
window.globalTerminalSessionId = "";
window.logger = logger;

logger.setDefaultLevel("warn");

setTimeout(() => {
  preloadSpecs();
}, 0);

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <ErrorBoundary>
      <LanguageProvider mainWindow={false}>
        <App />
      </LanguageProvider>
    </ErrorBoundary>
  </React.StrictMode>,
);
