# CSSStyleSheet: Obtaining a StyleSheet

A stylesheet is associated with at most one `Document`, which it applies to (unless `disabled`). A list of `CSSStyleSheet` objects for a given document can be obtained using the `Document.styleSheets` property. A specific style sheet can also be accessed from its _owner_ object (`Node` or `CSSImportRule`), if any.

A `CSSStyleSheet` object is created and inserted into the document's `Document.styleSheets` list automatically by the browser, when a stylesheet is loaded for a document.

A (possibly incomplete) list of ways a stylesheet can be associated with a document follows:

<table class="no-markdown">
  <thead>
    <tr>
      <th scope="col">
        Reason for the style sheet to be associated with the document
      </th>
      <th scope="col">
        Appears in <code>document.<br />styleSheets</code> list
      </th>
      <th scope="col">
        Getting the owner element/rule given the style sheet object
      </th>
      <th scope="col">The interface for the owner object</th>
      <th scope="col">Getting the CSSStyleSheet object from the owner</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td>
        `<style>` and `<link>`
        elements in the document
      </td>
      <td>Yes</td>
      <td>`.ownerNode`</td>
      <td>
        `HTMLLinkElement`,<br />`HTMLStyleElement`,<br />or
        `SVGStyleElement`
      </td>
      <td>
        `HTMLLinkElement.sheet`,<br />`HTMLStyleElement.sheet`,<br />or
        `SVGStyleElement.sheet`
      </td>
    </tr>
    <tr>
      <td>
        CSS `@import` rule in other style sheets applied to
        the document
      </td>
      <td>Yes</td>
      <td>
        `.ownerRule`
      </td>
      <td>`CSSImportRule`</td>
      <td>
        `.styleSheet`
      </td>
    </tr>
    <tr>
      <td>
        <code>&#x3C;?xml-stylesheet ?></code> processing instruction in the
        (non-HTML) document
      </td>
      <td>Yes</td>
      <td>`.ownerNode`</td>
      <td>`ProcessingInstruction`</td>
      <td>
        `.sheet`
      </td>
    </tr>
    <tr>
      <td>
        JavaScript <a href="/en-US/docs/Web/JavaScript/Reference/Statements/import/with"><code>import ... with { type: "css" }</code></a>
      </td>
      <td>No</td>
      <td>N/A</td>
      <td>N/A</td>
      <td>N/A</td>
    </tr>
    <tr>
      <td>HTTP Link Header</td>
      <td>Yes</td>
      <td><em>N/A</em></td>
      <td>N/A</td>
      <td>N/A</td>
    </tr>
    <tr>
      <td>User agent (default) style sheets</td>
      <td>No</td>
      <td>N/A</td>
      <td>N/A</td>
      <td>N/A</td>
    </tr>
  </tbody>
</table>

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CSSStyleSheet. Licence: CC BY-SA 2.5, code examples CC0.
