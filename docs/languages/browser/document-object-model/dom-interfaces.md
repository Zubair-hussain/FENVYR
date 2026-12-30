# Document Object Model (DOM): DOM interfaces

The following are all interfaces defined by the DOM specification:

- `AbortController`
- `AbortSignal`
- `AbstractRange`
- `Attr`
- `CDATASection`
- `CharacterData`
- `Comment`
- `CustomEvent`
- `Document`
- `DocumentFragment`
- `DocumentType`
- `DOMError` (deprecated)
- `DOMException`
- `DOMImplementation`
- `DOMParser`
- `DOMTokenList`
- `Element`
- `Event`
- `EventTarget`
- `HTMLCollection`
- `MutationObserver`
- `MutationRecord`
- `NamedNodeMap`
- `Node`
- `NodeIterator`
- `NodeList`
- `ProcessingInstruction`
- `QuotaExceededError`
- `Range`
- `ShadowRoot`
- `StaticRange`
- `Text`
- `TreeWalker`
- `XMLDocument`
- `XPathEvaluator`
- `XPathExpression`
- `XPathResult`
- `XSLTProcessor`

This guide is about the objects and the actual _things_ you can use to manipulate the DOM hierarchy. There are many points where understanding how these work can be confusing. For example, the object representing the HTML `form` element gets its `name` property from the `HTMLFormElement` interface but its `className` property from the `HTMLElement` interface. In both cases, the property you want is in that form object.

But the relationship between objects and the interfaces that they implement in the DOM can be confusing, and so this section attempts to say a little something about the actual interfaces in the DOM specification and how they are made available.

### Interfaces and objects

Many objects implement several different interfaces. The table object, for example, implements a specialized `HTMLTableElement` interface, which includes such methods as `createCaption` and `insertRow`. But since it's also an HTML element, `table` implements the `Element` interface described in the DOM `Element` Reference chapter. And finally, since an HTML element is also, as far as the DOM is concerned, a node in the tree of nodes that make up the object model for an HTML or XML page, the table object also implements the more basic `Node` interface, from which `Element` derives.

When you get a reference to a `table` object, as in the following example, you routinely use all three of these interfaces interchangeably on the object, perhaps without knowing it.

```js
const table = document.getElementById("table");
const tableAttrs = table.attributes; // Node/Element interface
for (const attr of tableAttrs) {
  // HTMLTableElement interface: border attribute
  if (attr.nodeName.toLowerCase() === "border") {
    table.border = "1";
  }
}
// HTMLTableElement interface: summary attribute
table.summary = "note: increased border";
```

### Fundamental data types

This page tries to describe the various objects and types in simple terms. But there are a number of different data types being passed around the API that you should be aware of.

> [!NOTE]
> Because the vast majority of code that uses the DOM revolves around manipulating HTML documents, it's common to refer to the nodes in the DOM as **elements**, although strictly speaking not every node is an element.

The following table briefly describes these data types.

<table class="standard-table">
  <thead>
    <tr>
      <th>Data type (Interface)</th>
      <th>Description</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td>`Document`</td>
      <td>
        When a member returns an object of type <code>document</code> (e.g., the
        <code>ownerDocument</code> property of an element returns the
        <code>document</code> to which it belongs), this object is the root
        <code>document</code> object itself. The
        <a href="/en-US/docs/Web/API/Document">DOM <code>document</code> Reference</a>
        chapter describes the <code>document</code> object.
      </td>
    </tr>
    <tr>
      <td>`Node`</td>
      <td>
        Every object located within a document is a node of some kind. In an
        HTML document, an object can be an element node but also a text node or
        attribute node.
      </td>
    </tr>
    <tr>
      <td>`Element`</td>
      <td>
        The <code>element</code> type is based on <code>node</code>. It refers
        to an element or a node of type <code>element</code> returned by a
        member of the DOM API. Rather than saying, for example, that the
        `document.createElement()` method returns an
        object reference to a <code>node</code>, we just say that this method
        returns the <code>element</code> that has just been created in the DOM.
        <code>element</code> objects implement the DOM
        <code>Element</code> interface and also the more basic
        <code>Node</code> interface, both of which are included together in this
        reference. In an HTML document, elements are further enhanced by the
        HTML DOM API's `HTMLElement` interface as well as
        other interfaces describing capabilities of specific kinds of elements
        (for instance, `HTMLTableElement` for
        `<table>` elements).
      </td>
    </tr>
    <tr>
      <td>`Attr`</td>
      <td>
        When an <code>attribute</code> is returned by a member (e.g., by the
        <code>createAttribute()</code> method), it is an object reference that
        exposes a special (albeit small) interface for attributes. Attributes
        are nodes in the DOM just like elements are, though you may rarely use
        them as such.
      </td>
    </tr>
  </tbody>
</table>

There are also some common terminology considerations to keep in mind. It's common to refer to any `Attr` node as an `attribute`, for example, and to refer to an array of DOM nodes as a `nodeList`. You'll find these terms and others to be introduced and used throughout the documentation.

The `document` and `window` objects are the objects whose interfaces you generally use most often in DOM programming. In simple terms, the `window` object represents something like the browser, and the `document` object is the root of the document itself. `Element` inherits from the generic `Node` interface, and together these two interfaces provide many of the methods and properties you use on individual elements. These elements may also have specific interfaces for dealing with the kind of data those elements hold, as in the `table` object example in the previous section.

### Obsolete DOM interfaces

The Document Object Model has been highly simplified. To achieve this, the following interfaces in the different DOM level 3 or earlier specifications have been removed. They are no longer available to web developers.

- `DOMConfiguration`
- `DOMErrorHandler`
- `DOMImplementationList`
- `DOMImplementationRegistry`
- `DOMImplementationSource`
- `DOMLocator`
- `DOMObject`
- `DOMSettableTokenList`
- `DOMUserData`
- `ElementTraversal`
- `Entity`
- `EntityReference`
- `NameList`
- `Notation`
- `TypeInfo`
- `UserDataHandler`

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Document_Object_Model. Licence: CC BY-SA 2.5, code examples CC0.
