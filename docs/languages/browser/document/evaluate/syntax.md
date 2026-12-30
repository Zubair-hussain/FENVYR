# Document: evaluate() method: Syntax

```js
evaluate(xpathExpression, contextNode, namespaceResolver, resultType, result)
```

### Parameters

- `xpathExpression`
  - : A string representing the _xpath_ to be evaluated.
- `contextNode`
  - : The _context node_ for the query.
    It's common to pass `document` as the context node.
- `namespaceResolver` (optional)
  - : A function that will be passed any namespace prefixes
    and should return a string representing the namespace URI associated with that prefix.
    It will be used to resolve prefixes within the _xpath_ itself,
    so that they can be matched with the document.
    The value `null` is common for HTML documents or when no namespace prefixes are used.
    If omitted, it defaults to `null`.
- `resultType` (optional)
  - : An integer that corresponds to the type of `XPathResult` to return.
    If omitted, it defaults to `ANY_TYPE` (`0`).
    The following values are possible:
    - `ANY_TYPE` (`0`)
      - : Whatever type naturally results from the given expression.
    - `NUMBER_TYPE` (`1`)
      - : A result set containing a single number. Useful, for example, in an
        _xpath_ expression using the `count()` function.
    - `STRING_TYPE` (`2`)
      - : A result set containing a single string.
    - `BOOLEAN_TYPE` (`3`)
      - : A result set containing a single boolean value. Useful, for example, an
        _xpath_ expression using the `not()` function.
    - `UNORDERED_NODE_ITERATOR_TYPE` (`4`)
      - : A result set containing all the nodes matching the expression. The nodes
        in the result set are not necessarily in the same order they appear in
        the document.
        > [!NOTE]
        > Results of this type contain references to nodes in the document.
        > Modifying a node will invalidate the iterator.
        > After modifying a node, attempting to iterate through the results will result in an error.
    - `ORDERED_NODE_ITERATOR_TYPE` (`5`)
      - : A result set containing all the nodes matching the expression. The nodes
        in the result set are in the same order they appear in the document.
        > [!NOTE]
        > Results of this type contain references to nodes in the document.
        > Modifying a node will invalidate the iterator.
        > After modifying a node, attempting to iterate through the results will result in an error.
    - `UNORDERED_NODE_SNAPSHOT_TYPE` (`6`)
      - : A result set containing snapshots of all the nodes matching the
        expression. The nodes in the result set are not necessarily in the same
        order they appear in the document.
        > [!NOTE]
        > Results of this type are snapshots, which are essentially lists of matched nodes.
        > You can make changes to the document by altering snapshot nodes.
        > Modifying the document doesn't invalidate the snapshot;
        > however, if the document is changed, the snapshot may not correspond to the current state of the document,
        > since nodes may have moved, been changed, added, or removed.
    - `ORDERED_NODE_SNAPSHOT_TYPE` (`7`)
      - : A result set containing snapshots of all the nodes matching the
        expression. The nodes in the result set are in the same order they
        appear in the document.
        > [!NOTE]
        > Results of this type are snapshots, which are essentially lists of matched nodes.
        > You can make changes to the document by altering snapshot nodes.
        > Modifying the document doesn't invalidate the snapshot;
        > however, if the document is changed, the snapshot may not correspond to the current state of the document,
        > since nodes may have moved, been changed, added, or removed.
    - `ANY_UNORDERED_NODE_TYPE` (`8`)
      - : A result set containing any single node that matches the expression. The
        node is not necessarily the first node in the document that matches the
        expression.
    - `FIRST_ORDERED_NODE_TYPE` (`9`)
      - : A result set containing the first node in the document that matches the
        expression.

- `result` (optional)
  - : An existing `XPathResult` to use for the results. If set to `null` or omitted, the method will create and return a new `XPathResult`.

### Return value

An `XPathResult` linking to the selected nodes. If `result` was `null`, it is a new object,
if not, it is the same object as the one passed as the `result` parameter.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document/evaluate. Licence: CC BY-SA 2.5, code examples CC0.
