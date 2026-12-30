# React DevTools for agents: Troubleshooting

#### My agent doesn't see any React tools

Check that [third-party developer tools](https://developer.chrome.com/blog/devtools-for-agents-3p-tools) are enabled in your Chrome DevTools MCP setup. Then check that the page selected in Chrome DevTools MCP imports `react-devtools-cdt-mcp/register`. The tools are discovered per page, when the page loads or is selected.

#### The component tree is empty

`react-devtools-cdt-mcp/register` was imported after React initialized. Move the import to the very first line of your entry file, before any import that loads `react-dom`.

#### I'm getting an error about a browser-like environment

`react-devtools-cdt-mcp/register` throws if it's imported outside a browser, for example during server rendering or in tests. Import it only from client-side code, or call `register()` from the package root yourself where it's safe.

#### Source locations and owner stacks are empty

This data only exists in development builds of React. Make sure you're running your app's development server rather than a production build.

#### A uid stopped working

Uids don't survive page reloads. After a reload, get fresh uids with `react_get_component_tree` or `react_find_components`.

---
Source: React documentation by Meta, https://react.dev/reference/dev-tools/react-devtools-cdt-mcp. Licence: CC BY 4.0.
