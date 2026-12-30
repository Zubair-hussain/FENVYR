# `repeat()` CSS function: Description

The `repeat()` function represents a repeated fragment within a comma- or space-separated values list, that allows a recurring pattern to be written in a more compact form that can be repeated a specified number of times or can be auto-repeated.

The generic form of the `repeat()` syntax is, approximately,

```css
repeat( <repeat-count>, <values-list> )
```

The first argument, the **repeat count**, specifies the number of repetitions. It defines the number of times the list of values defined in the second parameter should be repeated. It is specified either as an integer value of `1` or more or as the keyword `auto-fill`, `auto-fit`, or `auto`.

The second argument is a comma- or space-separated list of values that are valid for the property in which the `repeat()` appears. It specifies the **repeated value type**, which is generally the _tracks_ or _rule feature(s)_ to be repeated.

- **tracks**:
  - : Specifies the set of tracks that will be repeated. Fundamentally this consists of one or more space-separated values, where each value represents the size of that track. Each size is specified using either a [`<track-size>`](#track-size) value or a [`<fixed-size>`](#fixed-size) value. You can also specify one or more [line names](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Grid_layout/Named_grid_lines) before or after each track, by providing [`<line-names>`](#line-names) values before and/or after the track size.
- **rule feature**:
  - : Specifies the rule feature that will be repeated. This is either a comma separated list of `&lt;color>`, `line-width`, or `line-style` values, or a comma-separated list of shorthand declarations setting the line's color, width, and style.

### Syntax forms

The syntax of the `repeat()` function has several forms:

- `<track-repeat>` = `repeat( <integer>, [ <line-names>? <track-size> ]+ <line-names>? )`
  - : The `<integer>` sets the repeat count.

    The `<track-size>` values set the track size. A `<track-size>` is either a `&lt;length-percentage&gt;`, a `&lt;flex&gt;` value (a positive `fr` unit value), or the keyword `min-content`, `max-content`, or `auto`, a `fit-content()` function with a `<length-percentage>` parameter, or a `minmax()` function. For `minmax()` track values, the `min` is either a `<length-percentage>`, or the `min-content`, `max-content`, or `auto` keyword while the `max` can be any of those, or a `<flex>` value.

    Each `<track-size>` is optionally preceded by `<line-names>`, which are zero or more space-separated `&lt;custom-ident&gt;` values enclosed in square brackets.

    An ending `<line-names>` is optional.

- `<auto-repeat>` = `repeat( auto-fill | auto-fit, [ <line-names>? <fixed-size> ]+ <line-names>? )`
  - : The `auto-fill` or `auto-fit` keyword sets the repeat count

    The `<fixed-size>` sets the track size. A `<fixed-size>` is either a `<length-percentage>` value, or a `minmax()` function with either the `min` or the `max` being a `<length-percentage>` and the other value also being a `<length-percentage>`, or set to the keyword `min-content`, `max-content`, or `auto`.

    Each `<fixed-size>` is optionally preceded by `<line-names>`.

    The ending `<line-names>` is optional.

- `<fixed-repeat>` = `repeat( <integer>, [ <line-names>? <fixed-size> ]+ <line-names>? )`
  - : Same as `<auto-repeat>`, except the `<integer>` sets the repeat count, so there is no auto-repeating.

- `<name-repeat>` = `repeat( [ <integer> | auto-fill ], <line-names>+)`
  - : The integer or `auto-fill` keyword sets the repeat count

    The `<line-names>` are one or more space-separated `&lt;custom-ident&gt;` values enclosed in square brackets.

    These line names (rather than track sizes) are relevant for [`subgrid`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Grid_layout/Subgrid).

- `<repeat-value-type>` = `repeat( <integer> , <value># )`
  - : The `<integer>` sets the repeat count.

    The `<value>` is one or more comma-separated valid values for the property on which the `repeat()` function is applied.

    Multiple `repeat()` functions of the `<repeat-value-type>` may be used within a single value declaration.

- `<auto-repeat-value-type>` = `repeat( auto , <value># )`
  - : The `auto` keyword specifies an auto repeater. An auto repeater will be used to fill in values for gaps that would not otherwise receive values from other parts of the list.

    The `<value>` is one or more comma-separated valid values for the property on which the `repeat()` function is applied.

    At most one `repeat()` in a given list of values may be an auto repeater.

### Auto-fit versus auto-fill

When the first parameter of the `repeat()` function is a keyword, either `auto-fill`, `auto-fit`, or `auto`, rather than an integer, it creates an auto-repeater. An auto-repeating `repeat()` function repeats the values provided as the second parameter as many times as necessary.

With `auto-fill`, if the container has a definite or maximum size set in the relevant axis, the number of repetitions is the largest possible positive integer that does not cause the content to overflow its container. Treating each track as its maximal track sizing function (each independent value used to define `grid-template-rows` or `grid-template-columns`), if that is definite. Otherwise, if there is no definite or maximum size defined, the `repeat()` function is a minimum track sizing function. If any number of repetitions would overflow, the repetition is `1`. Otherwise, if the grid container has a definite minimal size in the relevant axis, the number of repetitions is the smallest possible positive integer that fulfills that minimum requirement. Otherwise, the specified track list repeats only once.

The `auto-fit` value behaves the same as `auto-fill`, except that after placing the grid items any empty repeated tracks are collapsed. An empty track is one with no in-flow grid items placed into or spanning across it. (This can result in all tracks being collapsed, if they're all empty.)

A collapsed track is treated as having a single fixed track sizing function of `0px`, and the gutters on either side of it collapse.

For the purpose of finding the number of auto-repeated tracks, the user agent floors the track size to a user agent specified value (e.g., `1px`), to avoid dividing by zero.

### Use exceptions and rules

There are some rules and restrictions when using `repeat()`:

A property value can contain multiple `repeat()` functions.

```css
.wrapper {
  grid-template-columns:
    repeat(2, 10px)
    repeat(2, minmax(min-content, max-content));
}
```

A property value can contain, at most, one auto-repeat `repeat()` function.

```css
.wrapper {
  row-rule:
    repeat(auto, yellow 3px solid, red 1px dashed),
    repeat(auto, green 5px dotted);
}
```

If a property declaration uses `<auto-repeat>`, it is only allowed to use `<fixed-repeat>` for any additional `repeat()` calls. Automatic repetitions (`auto-fill` or `auto-fit`) cannot be combined with fully intrinsic or flexible sizes. For example, this is invalid, because it combines the `<auto-repeat>` form with the `<track-repeat>` form:

```css
.wrapper {
  grid-template-columns:
    repeat(auto-fill, 10px)
    repeat(2, minmax(min-content, max-content));
}
```

The `repeat()` notation cannot be nested within another `repeat()` function.

```css
.wrapper {
  grid-template-columns: repeat(
    2,
    minmax(min-content, max-content),
    repeat(3, 10px)
  );
  column-rule: repeat(
    auto,
    yellow 3px solid,
    repeat(5, green 5px dotted),
    red 1px dashed
  );
}
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/repeat. Licence: CC BY-SA 2.5, code examples CC0.
