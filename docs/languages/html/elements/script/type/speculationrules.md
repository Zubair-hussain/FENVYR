# `<script type="speculationrules">` HTML attribute value

The **`speculationrules`** value of the [`type`](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/script/type) attribute of the [`<script>` element](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/script) indicates that the body of the element contains speculation rules.

Speculation rules take the form of a JSON structure that determines what resources should be prefetched or prerendered by the browser. This is part of the `Speculation Rules API`.

> [!NOTE]
> Speculation rules can be defined inside external text files referenced by the `Speculation-Rules` HTTP header, using the same [JSON representation provided below](#speculation_rules_json_representation). Specifying an HTTP header is useful in cases where developers are not able to directly modify the document itself.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/HTML/Reference/Elements/script/type/speculationrules. Licence: CC BY-SA 2.5, code examples CC0.
