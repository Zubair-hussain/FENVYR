# `random-item()` CSS function: Description

The `random-item()` function lets you add variety to a page without JavaScript, allowing you to provide a list of valid values from which the browser selects one at random. For example, by providing a list of color values, you can apply a randomly chosen accent color to each card in a group of cards. Similarly, by providing a list of animation names, each card can have a randomly selected animation applied.

The first parameter is the `<random-key>`, which defines which random functions in the document share the same random base value. The `<random-key>` is required and must be the first parameter. This differs from `random()`, where the `<random-key>` is optional (but still the first parameter if present). This is because the items can be any value, including values that look like a `<random-key>`, such as a `dashed-ident`. Without a required `<random-key>`, the browser couldn't tell whether the first argument is a `<random-key>` or an item.

The second parameter is a comma-separated list of items (values) to choose from. Each item should be a valid value of the correct data type for the situation in which the function is used. Depending on the situation, a valid value may be a `var()` function, a space-separated list of values, or even empty. The function returns one item from the comma-separated list, chosen randomly. Each item has the same chance of being chosen.

### Substitution

The `random-item()` function works like `var()`: it is substituted with the chosen item before the property value is checked. This has the following effects:

- A declaration that uses `random-item()` is valid as long as the `random-item()` function itself is written correctly. The browser doesn't check whether the items are valid values for the property, or whether the first argument is a valid `<random-key>`.
- The item is chosen when the element's [computed value](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#computed_value) is determined. The chosen item, not the `random-item()` function, is inherited, so child elements that inherit the property get the same value as their parent.
- If the chosen item isn't a valid value for the property, or the first argument isn't a valid `<random-key>`, the declaration is [invalid at computed-value time](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Syntax/Error_handling#invalid_custom_properties). Unlike an invalid declaration, it isn't ignored in favor of other declarations: the property is set to its [inherited](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Inheritance) value if it's an inherited property, or to its [initial](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Property_value_processing#initial_value) value otherwise.

### Sharing random choices

The `random-key` determines which random functions share a random base value. When two `random-item()` functions share a random base value and have the same number of items, they always choose the item at the same position. This lets you make several random choices that match each other, as shown in the [Matching random choices across properties](#matching_random_choices_across_properties) example.

A `random-item()` function and a `random()` function with the same `<random-key>` also share a random base value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Reference/Values/random-item. Licence: CC BY-SA 2.5, code examples CC0.
