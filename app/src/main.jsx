import React from "react";
import { createRoot } from "react-dom/client";
import "@fontsource-variable/inter";
import "@fontsource-variable/jetbrains-mono";
import { App, QuotaPopView } from "./App.jsx";
import "./styles.css";

const isQuotaPop = new URLSearchParams(window.location.search).get("view") === "quota-pop";

createRoot(document.getElementById("root")).render(
  <React.StrictMode>
    {isQuotaPop ? <QuotaPopView /> : <App />}
  </React.StrictMode>,
);
