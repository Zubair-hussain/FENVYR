# DocumentType

The **`DocumentType`** interface represents a `Node` containing a doctype.

## Instance properties

_Inherits properties from its parent, `Node`._

- `DocumentType.name` (read-only)
  - : The type of the document. It is always `"html"` for HTML documents, but will vary for XML documents.
- `DocumentType.publicId` (read-only)
  - : A string with an identifier of the type of document. Empty if the doctype given specifies no public ID.
- `DocumentType.systemId` (read-only)
  - : A string containing the URL to the associated DTD. Empty if the doctype given specifies no system ID.

## Instance methods

_Inherits methods from its parent, `Node`._

- `DocumentType.after()`
  - : Inserts a set of `Node` objects or strings in the children list of the
    object's parent, just after this node.
- `DocumentType.before()`
  - : Inserts a set of `Node` objects or strings in the children list of the
    object's parent, just before this node.
- `DocumentType.remove()`
  - : Removes this object from its parent children list.
- `DocumentType.replaceWith()`
  - : Replaces the document type with a set of given nodes.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/DocumentType. Licence: CC BY-SA 2.5, code examples CC0.
