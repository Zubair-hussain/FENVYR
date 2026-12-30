# CDATASection

The **`CDATASection`** interface represents a CDATA section
that can be used within XML to include extended portions of unescaped text.
When inside a CDATA section, the symbols `<` and `&` don't need escaping
as they normally do.

In XML, a CDATA section looks like:

```xml
<![CDATA[ … ]]>
```

For example:

```xml
<foo>
  Here is a CDATA section: <![CDATA[ < > & ]]> with all kinds of unescaped text.
</foo>
```

The only sequence which is not allowed within a CDATA section is the closing sequence
of a CDATA section itself, `]]>`.

> [!NOTE]
> CDATA sections should not be used within HTML. They are considered comments and are not displayed.

## Instance properties

_This interface has no specific properties and implements those of its parent
`Text`._

## Instance methods

_This interface has no specific methods and implements those of its parent
`Text`._

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/CDATASection. Licence: CC BY-SA 2.5, code examples CC0.
