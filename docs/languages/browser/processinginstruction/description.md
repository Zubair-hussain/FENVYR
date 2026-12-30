# ProcessingInstruction: Description

Processing instructions, as the name suggests, specify how to process a document. They can include stylesheets for XML documents, placeholders for HTML documents, or other processing instructions.

Processing instructions are `Nodes` rather than `Elements`. They don't have children or cause nesting (as demonstrated in our [Patching example](#usage_with_template_for_patching)), and therefore don't change the shape of the [Document Object Model (DOM)](https://developer.mozilla.org/en-US/docs/Web/API/Document_Object_Model).

Initially, `ProcessingInstruction` nodes were only supported in XML documents, not HTML documents. In non-supporting browsers, processing instructions will be interpreted as comments and represented as `Comment` objects in the DOM tree.

When written in documents directly, rather than created by `document.createProcessingInstruction()`, they begin and end with `<?` and `?>` delimiters, and contain a `target` and optional `data` attributes. For example:

```xml
<?my-target name="my-name"?>
```

When written in HTML, processing instructions can be provided with or without the trailing `?`, and the browser will add it if not supplied when parsing the DOM. Both `<?my-target?>` and `<?my-target>` are therefore valid. XML is stricter and requires the trailing `?`.

HTML also has [more restrictions on the `target` name](https://html.spec.whatwg.org/multipage/parsing.html#processing-instruction-target-state) in the HTML parser for backwards compatibility. Effectively, it must match `[A-Za-z_][-_A-Za-z0-9]*` or it is processed as a comment.

Although the syntax is identical to that of processing instructions, the [XML declaration](https://developer.mozilla.org/en-US/docs/Web/XML/Guides/XML_introduction#xml_declaration) (`<?xml version="1.0"?>`) is not considered to be a processing instruction and is not added to the DOM.

User-defined processing instructions cannot begin with `"xml"`, as `xml`-prefixed processing-instruction target names are reserved by the XML specification for particular, standard uses (for example, `<?xml-stylesheet ?>`).

For backwards compatibility, if the target is `xml` or `xml-stylesheet`, the processing instruction is parsed as a comment in an HTML document. This applies whether it is included in the original HTML or inserted using a method such as `Element.innerHTML`.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/ProcessingInstruction. Licence: CC BY-SA 2.5, code examples CC0.
