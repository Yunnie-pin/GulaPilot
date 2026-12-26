import "@fontsource/b612/400.css"
import "@fontsource/b612/700.css"
import "@fontsource/saira-condensed/600.css"
import "@fontsource/saira-condensed/700.css"
import { StrictMode } from "react"
import { createRoot } from "react-dom/client"
import { App } from "./App"
import "./app.css"

const root = document.getElementById("root")
if (!root) throw new Error("The #root element is missing")

createRoot(root).render(
  <StrictMode>
    <App />
  </StrictMode>,
)
