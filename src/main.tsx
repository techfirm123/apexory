
import React from "react";
import ReactDOM from "react-dom/client";

import App from "./App";
import "./styles.css";
import "./apexory-design.css";
import "./command-centre.css";
import "./apexory-experience-tokens.css";
import "./discovery-home.css";
import "./discovery-archive-home.css";

const rootElement = document.getElementById("root");

if (!rootElement) {
  throw new Error("Apexory application root was not found.");
}

ReactDOM.createRoot(rootElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>
);
