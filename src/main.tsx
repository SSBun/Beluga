import React from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { PermissionGuide } from "./PermissionGuide";
import { StatusMenu } from "./StatusMenu";
import { UpdatePanel } from "./UpdatePanel";
import { LanguageProvider } from "./i18n";
import "./style.css";

const parameters = new URLSearchParams(window.location.search);
const isPermissionGuide = parameters.has("permission-guide");
const isStatusMenu = parameters.has("status-menu");
const isUpdater = parameters.has("updater");
if (isStatusMenu) document.documentElement.classList.add("status-menu-window");
createRoot(document.getElementById("root")!).render(<LanguageProvider mainWindow={!isStatusMenu && !isPermissionGuide && !isUpdater}>{isUpdater ? <UpdatePanel /> : isStatusMenu ? <StatusMenu /> : isPermissionGuide ? <PermissionGuide /> : <App />}</LanguageProvider>);
