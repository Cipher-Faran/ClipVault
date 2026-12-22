import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./index.css";

document.documentElement.dataset.theme = localStorage.getItem("theme") || "dark";
window.addEventListener("storage", event => {
  if (event.key === "theme") document.documentElement.dataset.theme = event.newValue || "dark";
});

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
