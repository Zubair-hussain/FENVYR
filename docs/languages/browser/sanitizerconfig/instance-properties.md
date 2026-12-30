# SanitizerConfig: Instance properties

- `elements`
  - : An array indicating the elements to allow when sanitizing HTML, optionally also specifying their allowed or removed attributes.

    Each element can be specified by name (a string), or as an object with the following properties:
    - `name`
      - : A string containing the name of the element.
    - `namespace` (optional)
      - : A string containing the namespace of the element.
        The default namespace is `"http://www.w3.org/1999/xhtml"`.
    - `attributes` (optional)
      - : An array indicating the attributes to allow on this (allowed) element when sanitizing HTML.

        Each attribute can be specified by name (a string), or as an object with the following properties:
        - `name`
          - : A string containing the name of the attribute.
        - `namespace` (optional)
          - : A string containing the namespace of the attribute, which defaults to `null`.

    - `removeAttributes` (optional)
      - : An array indicating the attributes to remove on this (allowed) element when sanitizing HTML.

        Each attribute can be specified by name (a string), or as an object with the following properties:
        - `name`
          - : A string containing the name of the attribute.
        - `namespace` (optional)
          - : A string containing the namespace of the attribute, which defaults to `null`.

- `removeElements`
  - : An array indicating the elements to remove when sanitizing HTML.

    Each element can be specified by name (a string), or as an object with the following properties:
    - `name`
      - : A string containing the name of the element.
    - `namespace` (optional)
      - : A string containing the namespace of the element.
        The default namespace is `"http://www.w3.org/1999/xhtml"`.

- `replaceWithChildrenElements`
  - : An array indicating the elements to replace with their content when sanitizing HTML.
    This is primarily used to strip styles from text (for example, you could use this to change `<b>some text</b>` to `some text`).

    Each element can be specified by name (a string), or as an object with the following properties:
    - `name`
      - : A string containing the name of the element.
    - `namespace` (optional)
      - : A string containing the namespace of the element.
        The default namespace is `"http://www.w3.org/1999/xhtml"`.

- `attributes`
  - : An array indicating the attributes to allow when sanitizing HTML.

    Each attribute can be specified by name (a string), or as an object with the following properties:
    - `name`
      - : A string containing the name of the attribute.
    - `namespace` (optional)
      - : A string containing the namespace of the attribute, which defaults to `null`.

- `removeAttributes`
  - : An array indicating the attributes to remove from elements when sanitizing HTML.

    Each attribute can be specified by name (a string), or as an object with the following properties:
    - `name`
      - : A string containing the name of the attribute.
    - `namespace` (optional)
      - : A string containing the namespace of the attribute, which defaults to `null`.

- `processingInstructions`
  - : An array indicating the processing instruction to allow when sanitizing HTML.

- `comments`
  - : `true` if comments are allowed, and `false` if they are to be removed.
- `dataAttributes`
  - : `true` if all `data-*` attributes will be allowed (in which case `data-*` attributes must not be listed in the `attributes` array).
    If `false`, any `data-*` attributes to be allowed must be listed in the `attributes` array.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/SanitizerConfig. Licence: CC BY-SA 2.5, code examples CC0.
