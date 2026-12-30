# `<dimension>` CSS type

The **`<dimension>`** [CSS](https://developer.mozilla.org/en-US/docs/Web/CSS) [data type](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/Values/Data_types) represents a `&lt;number&gt;` with a unit attached to it, for example `10px`.

CSS uses dimensions to specify distances (`&lt;length&gt;`), durations (`&lt;time&gt;`), frequencies (`&lt;frequency&gt;`), resolutions (`resolution`), and other quantities.

## Syntax

The syntax of `<dimension>` is a `&lt;number&gt;` immediately followed by a unit which is an identifier. Unit identifiers are case insensitive.

## Examples

### Valid dimensions

```plain
12px      12 pixels
1rem      1 rem
1.2pt     1.2 points
2200ms    2200 milliseconds
5s        5 seconds
200hz     200 Hertz
200Hz     200 Hertz (values are case insensitive)
```

### Invalid dimensions

```plain
12 px       The unit must come immediately after the number.
12"px"      Units are identifiers and therefore unquoted.
3sec        The seconds unit is abbreviated "s" not "sec".
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/dimension. Licence: CC BY-SA 2.5, code examples CC0.
