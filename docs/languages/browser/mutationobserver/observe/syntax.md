# MutationObserver: observe() method: Syntax

```js
observe(target, options)
```

### Parameters

- `target`
  - : A DOM `Node` (which may be an `Element`) within the DOM
    tree to watch for changes, or to be the root of a subtree of nodes to be watched.
- `options`
  - : An object providing options that describe which DOM mutations should be reported to `mutationObserver`'s `callback`.
    At a minimum, one of `childList`, `attributes`, and/or `characterData` must be `true` when you call `observe()`.
    Otherwise, a `TypeError` exception will be thrown.

    Options are as follows:
    - `subtree` (optional)
      - : Set to `true` to extend monitoring to the entire subtree of nodes rooted at `target`.
        All of the other properties are then extended to all of the nodes in the subtree instead of applying solely to the `target` node. The default value is `false`. Note that if a descendant of `target` is removed, changes in that descendant subtree will continue to be observed, until the notification about the removal itself has been delivered.
    - `childList` (optional)
      - : Set to `true` to monitor the target node (and, if `subtree` is `true`, its descendants) for the addition of new child nodes or removal of existing child nodes.
        The default value is `false`.
    - `attributes` (optional)
      - : Set to `true` to watch for changes to the value of attributes on the node or nodes being monitored. The default value is `true` if either of `attributeFilter` or `attributeOldValue` is specified, otherwise the default value is `false`.
    - `attributeFilter` (optional)
      - : An array of specific attribute names to be monitored.
        If this property isn't included, changes to all attributes cause mutation notifications.
    - `attributeOldValue` (optional)
      - : Set to `true` to record the previous value of any attribute that changes when monitoring the node or nodes for attribute changes;
        See [Monitoring attribute values](#monitoring_attribute_values) for an example of watching for attribute changes and recording values.
        The default value is `false`.
    - `characterData` (optional)
      - : Set to `true` to monitor the specified target node (and, if `subtree` is `true`, its descendants) for changes to the character data contained within the node or nodes.
        The default value is `true` if `characterDataOldValue` is specified, otherwise the default value is `false`.
    - `characterDataOldValue` (optional)
      - : Set to `true` to record the previous value of a node's text whenever the text changes on nodes being monitored.
        The default value is `false`.

### Return value

None (`undefined`).

### Exceptions

- `TypeError`
  - : Thrown in any of the following circumstances:
    - The `options` are configured such that nothing will actually be monitored.
      (For example, if `childList`, `attributes`, and `characterData` are all `false`.)
    - The value of `options.attributes` is `false` (indicating that attribute changes are not to be monitored), but `attributeOldValue` is `true` and/or
      `attributeFilter` is present.
    - The `characterDataOldValue` option is `true` but `characterData` is `false` (indicating that character changes are not to be monitored).

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/MutationObserver/observe. Licence: CC BY-SA 2.5, code examples CC0.
