# XSLTProcessor: Instance methods

- `XSLTProcessor.importStylesheet()` (deprecated)
  - : Imports the XSLT stylesheet.
    If the given node is a document node, you can pass in a full XSL Transform or a [literal result element transform](https://www.w3.org/TR/xslt-30/#literal-result-element);
    otherwise, it must be an `<xsl:stylesheet>` or `<xsl:transform>` element.
- `XSLTProcessor.transformToFragment()` (deprecated)
  - : Transforms the node source by applying the XSLT stylesheet imported using the `XSLTProcessor.importStylesheet()` function.
    The owner document of the resulting document fragment is the owner node.
- `XSLTProcessor.transformToDocument()` (deprecated)
  - : Transforms the node source applying the XSLT stylesheet given importing using the `XSLTProcessor.importStylesheet()` function.
- `XSLTProcessor.setParameter()` (deprecated)
  - : Sets a parameter (`<xsl:param>`) value in the XSLT stylesheet that was imported.
- `XSLTProcessor.getParameter()` (deprecated)
  - : Gets the value of a parameter from the XSLT stylesheet.
- `XSLTProcessor.removeParameter()` (deprecated)
  - : Removes the parameter if it was previously set.
    This will make the `XSLTProcessor` use the default value for the parameter as specified in the XSLT stylesheet.
- `XSLTProcessor.clearParameters()` (deprecated)
  - : Removes all set parameters from the `XSLTProcessor`.
    The `XSLTProcessor` will then use the default values specified in the XSLT stylesheet.
- `XSLTProcessor.reset()` (deprecated)
  - : Removes all parameters and stylesheets from the `XSLTProcessor`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/XSLTProcessor. Licence: CC BY-SA 2.5, code examples CC0.
