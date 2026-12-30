# Logical properties for floating and positioning: Mapped properties and values

The table below details the logical properties and values discussed in this guide along with their physical properties and values mappings. They assume a horizontal `writing-mode`, with a left-to-right direction.

| Logical property or value          | Physical property or value       |
| ---------------------------------- | -------------------------------- |
| `float`: inline-start | `float`: left       |
| `float`: inline-end   | `float`: right      |
| `clear`: inline-start | `clear`: left       |
| `clear`: inline-end   | `clear`: right      |
| `inset-inline-start`  | `left`              |
| `inset-inline-end`    | `right`             |
| `inset-block-start`   | `top`               |
| `inset-block-end`     | `bottom`            |
| `text-align`: start   | `text-align`: left  |
| `text-align`: end     | `text-align`: right |

In addition to these mapped properties, there are some additional shorthand properties made possible by being able to address block and inline dimensions. These have no mapping to physical properties, aside from the `inset` property.

| Logical property            | Purpose                                                                         |
| --------------------------- | ------------------------------------------------------------------------------- |
| `inset-inline` | Sets both of the above inset values for the inline dimension simultaneously.    |
| `inset-block`  | Sets both of the above inset values for the block dimension simultaneously.     |
| `inset`        | Sets all four inset values simultaneously with physical mapping of multi-value. |

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Logical_properties_and_values/Floating_and_positioning. Licence: CC BY-SA 2.5, code examples CC0.
