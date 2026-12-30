# Logical properties for margins, borders, and padding: Mappings for margins, borders, and padding

The module details mappings for each logical value to a physical counterpart. The table below maps these values for when the `writing-mode` is `horizontal-tb` — with a left to right direction. The inline direction therefore runs horizontally — left to right — and `margin-inline-start` would be equivalent to `margin-left`.

If you were using a `horizontal-tb` writing mode with a right-to-left text direction then `margin-inline-start` would be the same as `margin-right`, and in a vertical writing mode it would be the same as using `margin-top`.

| Logical property | Physical property |
| ----------------------------------------------------- | -------------------------------------------------------- |
| `border-block-end`                       | `border-bottom`                             |
| `border-block-end-color`                 | `border-bottom-color`                       |
| `border-block-end-style`                 | `border-bottom-style`                       |
| `border-block-end-width`                 | `border-bottom-width`                       |
| `border-block-start`                     | `border-top`                                |
| `border-block-start-color`               | `border-top-color`                          |
| `border-block-start-style`               | `border-top-style`                          |
| `border-block-start-width`               | `border-top-width`                          |
| `border-inline-end`                      | `border-right`                              |
| `border-inline-end-color`                | `border-right-color`                        |
| `border-inline-end-style`                | `border-right-style`                        |
| `border-inline-end-width`                | `border-right-width`                        |
| `border-inline-start`                    | `border-left`                               |
| `border-inline-start-color`              | `border-left-color`                         |
| `border-inline-start-style`              | `border-left-style`                         |
| `border-inline-start-width`              | `border-left-width`                         |
| `border-start-start-radius`              | `border-top-left-radius`                    |
| `border-end-start-radius`                | `border-bottom-left-radius`                 |
| `border-start-end-radius`                | `border-top-right-radius`                   |
| `border-end-end-radius`                  | `border-bottom-right-radius`                |
| `margin-block-end`                       | `margin-bottom`                             |
| `margin-block-start`                     | `margin-top`                                |
| `margin-inline-end`                      | `margin-right`                              |
| `margin-inline-start`                    | `margin-left`                               |
| `padding-block-end`                      | `padding-bottom`                            |
| `padding-block-start`                    | `padding-top`                               |
| `padding-inline-end`                     | `padding-right`                             |
| `padding-inline-start`                   | `padding-left`                              |

There are also some additional shorthands, made possible because we can target both block or both inline edges of the box simultaneously. These shorthands have no physical equivalent.

| Property                           | Purpose                                                                                                                |
| ---------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `border-block`        | Sets `border-color`, `border-style`, and `border-width` for both block borders. |
| `border-block-color`  | Sets `border-color` for both block borders.                                                                            |
| `border-block-style`  | Sets `border-style` for both block borders.                                                                            |
| `border-block-width`  | Sets `border-width` for both block borders.                                                                            |
| `border-inline`       | Sets `border-color`, `-style`, and `-width` for both inline borders.                                                   |
| `border-inline-color` | Sets `border-color` for both inline borders.                                                                           |
| `border-inline-style` | Sets `border-style` for both inline borders.                                                                           |
| `border-inline-width` | Sets `border-width` for both inline borders.                                                                           |
| `margin-block`        | Sets all the block `margin`s.                                                                             |
| `margin-inline`       | Sets all the inline `margin`s.                                                                                         |
| `padding-block`       | Sets the block `padding`.                                                                                 |
| `padding-inline`      | Sets the inline `padding`.                                                                                             |

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Logical_properties_and_values/Margins_borders_padding. Licence: CC BY-SA 2.5, code examples CC0.
