import React from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { PermissionGuide } from "./PermissionGuide";
import "./style.css";

const isPermissionGuide = new URLSearchParams(window.location.search).has("permission-guide");
createRoot(document.getElementById("root")!).render(isPermissionGuide ? <PermissionGuide /> : <App />);
