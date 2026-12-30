# Defining rule insets: Shorthand properties

In addition to the eight longhand properties, there are 15 shorthand properties.

### Defining a value for start _or_ end, row _or_ column, cap _and_ junction endpoints

There are shorthand properties that accept a single `<inset-value>`, setting both the cap and junction insets of either the starts or ends of column or row segments to the same value:

- `column-rule-inset-end`: Insets both the `column-rule-inset-cap-end` and `column-rule-inset-junction-end` to the same value, defining the bottom insets of all column segments.

- `column-rule-inset-start`: Insets both the `column-rule-inset-cap-start` and `column-rule-inset-junction-start` to the same value, defining the top insets of all column segments.

- `row-rule-inset-end`: Insets the end inset of all row segments, setting both the `row-rule-inset-cap-end` and `row-rule-inset-junction-end` to the same value.

- `row-rule-inset-start`: Insets the starts of all row segments, setting both the `row-rule-inset-cap-start` and `row-rule-inset-junction-start` to the same value.

### Defining a value for cap _or_ junction, row _or_ column, start _and_ end endpoints

You can use the following shorthands to inset the start and end endpoints of a particular type, in a row or column. The start and end endpoints can be set to the same value or two different values:

- `column-rule-inset-cap`: Specifies both the `column-rule-inset-cap-start` and `column-rule-inset-cap-end` properties. If you specify only one value, both properties are set to that value. If you specify two values, the first sets `column-rule-inset-cap-start` and the second sets `column-rule-inset-cap-end`.

- `column-rule-inset-junction`: Specifies both the `column-rule-inset-junction-start` and `column-rule-inset-junction-end` properties. If you specify only one value, both properties are set to that value. If you specify two values, the first sets `column-rule-inset-junction-start` and the second sets `column-rule-inset-junction-end`.

- `row-rule-inset-cap`: Specifies both the `row-rule-inset-cap-start` and `row-rule-inset-cap-end` values. If you specify only one value, both properties are set to that value. If you specify two values, `row-rule-inset-cap-start` is set to the first value and `row-rule-inset-cap-end` to the second.

- `row-rule-inset-junction`: Specifies both the `row-rule-inset-junction-start` and `row-rule-inset-junction-end` values. If you specify only one value, both properties are set to that value. If you specify two values, the first specifies `row-rule-inset-junction-start` and the second specifies `row-rule-inset-junction-end`.

### Column and row shorthands

You can use the following shorthands to set two of the previously discussed shorthands at the same time — either insetting all endpoints of a particular type, or insetting all start or end endpoints. These shorthands can also take one or two values:

- `rule-inset-cap`: Sets `column-rule-inset-cap` and `row-rule-inset-cap` to the same value.

- `rule-inset-junction`: Sets `column-rule-inset-junction` and `row-rule-inset-junction` to the same value.

- `rule-inset-end`: Sets `column-rule-inset-end` and `row-rule-inset-end` to the same value.

- `rule-inset-start`: Sets `column-rule-inset-start` and `row-rule-inset-start` to the same value.

### The `rule-inset` shorthands

There are three shorthand properties that inset all endpoints for column segments, row segments, or both. These properties offer more control than the end, start, cap, or junction shorthands, letting you set four endpoint types to different values.

- `row-rule-inset`: Specifies the `row-rule-inset-cap-start`, `row-rule-inset-cap-end`, `row-rule-inset-junction-start`, and `row-rule-inset-junction-end` properties as one to four `<inset-value>` values. If you set the cap insets to different values from the junction insets, separate them with a slash (`/`).

- `column-rule-inset`: Specifies the `column-rule-inset-cap-start`, `column-rule-inset-cap-end`, `column-rule-inset-junction-start`, and `column-rule-inset-junction-end` properties as one to four `<inset-value>` values. If you set the cap insets to different values from the junction insets, separate them with a slash (`/`).

- `rule-inset`: Sets the `column-rule-inset` and `row-rule-inset` properties to the same values. Specifies the `rule-inset-cap-start`, `rule-inset-cap-end`, `rule-inset-junction-start`, and `rule-inset-junction-end` properties as one to four `<inset-value>` values. If you set the cap insets to different values from the junction insets, separate them with a slash (`/`).

Considering there are 23 values, it is surprising that there is no shorthand to set eight different values.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Gaps/Rule_insets. Licence: CC BY-SA 2.5, code examples CC0.
