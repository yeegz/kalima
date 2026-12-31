import React from "react";
import ReactDOM from "react-dom/client";
import Reader from "./Reader";
import "@fontsource/alexandria/500.css";
import "@fontsource/alexandria/600.css";
import "@/i18n";

if (import.meta.env.PROD) {
  window.addEventListener("contextmenu", (e) => e.preventDefault());
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <Reader />
  </React.StrictMode>,
);
