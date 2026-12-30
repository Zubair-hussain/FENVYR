# React DevTools for agents: Reference

### Tools

`react-devtools-cdt-mcp` registers a tool group called `react`. Your agent calls these tools through Chrome DevTools MCP.

* `react_get_component_tree`: Returns a snapshot of the component tree.
* `react_find_components`: Finds components by name.
* `react_get_component_by_uid`: Returns a component's props and Hooks.
* `react_get_component_by_dom_element`: Returns the React host component for a DOM element.
* `react_get_parent_stack`: Returns where a component is mounted in the tree.
* `react_get_owner_stack`: Returns the components that created a component in their JSX.
* `react_get_owner_stack_trace`: Returns the owner stack of a component as a stack trace.
* `react_get_component_source`: Returns where a component is defined.
* `react_start_profiling`: Starts recording render timing.
* `react_stop_profiling`: Stops recording render timing.
* `react_get_trace_overview`: Returns a summary of every commit in a recording.
* `react_get_commit_report`: Returns which components rendered in a commit and how long each took.

Components are identified by short, stable uids like `"r5"`. A uid stays the same across every tool and across re-renders, but not across page reloads.

Every tool returns a plain, serializable object. If a tool fails, it returns an object with an `error` message instead.

---

### `register(target?)`

Call `register` to install the React DevTools hook and register the React tools with Chrome DevTools MCP yourself, instead of importing `react-devtools-cdt-mcp/register`.

```js
import { register } from 'react-devtools-cdt-mcp';

register();
```

#### Parameters

* **optional** `target`: The global object to install the hook on. Defaults to `globalThis`.

#### Returns

`register` returns an object with two properties:

* `facade`: The installed React DevTools hook and the state the tools read from.
* `unregister`: A function that stops registering the React tools with Chrome DevTools MCP.

#### Caveats

* Call `register` before React initializes, or React won't connect to the hook.
* Calling `register` again for the same `target` returns the existing registration.

---

---
Source: React documentation by Meta, https://react.dev/reference/dev-tools/react-devtools-cdt-mcp. Licence: CC BY 4.0.
