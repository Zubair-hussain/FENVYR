# React DevTools for agents: Setup

#### Install the package

<TerminalBlock>

npm install --save-dev react-devtools-cdt-mcp

</TerminalBlock>

#### Import it before React

Import the `register` entry point at the very top of your app's entry file, **before** anything imports `react-dom`:

```js
import 'react-devtools-cdt-mcp/register';

import { createRoot } from 'react-dom/client';
import App from './App';

createRoot(document.getElementById('root')).render(<App />);
```

`react-devtools-cdt-mcp` has to load before React does. If you import it after React, the tools won't see your components.

`react-devtools-cdt-mcp` connects to React the same way the React DevTools extension does, and makes React report every commit to it. This slows down your app, so only include it in development builds.

#### Set up Chrome DevTools MCP

Your agent needs [Chrome DevTools MCP](https://github.com/ChromeDevTools/chrome-devtools-mcp) with [third-party developer tools](https://developer.chrome.com/blog/devtools-for-agents-3p-tools) enabled. Follow the [Chrome DevTools MCP docs](https://github.com/ChromeDevTools/chrome-devtools-mcp#getting-started) to set it up. Once your agent opens a page that imports `react-devtools-cdt-mcp/register`, it can list and call the React tools.

---

---
Source: React documentation by Meta, https://react.dev/reference/dev-tools/react-devtools-cdt-mcp. Licence: CC BY 4.0.
