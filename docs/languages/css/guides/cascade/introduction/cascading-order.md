# Introduction to the CSS cascade: Cascading order

The cascading algorithm determines how to find the value to apply for each property for each document element. The following steps apply to the cascading algorithm:

1. **Relevance**: It first filters all the rules from the different sources to keep only the rules that apply to a given element. That means rules whose selector matches the given element and which are part of an appropriate `media` at-rule.
2. **Origin and importance**: Then it sorts these rules according to their importance, that is, whether or not they are followed by `!important`, and by their origin. Ignoring layers for the moment, the cascade order is as follows:

   | Precedence Order (low to high) | Origin                  | Importance   |
   | ------------------------------ | ----------------------- | ------------ |
   | 1                              | user-agent (browser)    | normal       |
   | 2                              | user                    | normal       |
   | 3                              | author (developer)      | normal       |
   | 4                              | CSS keyframe animations |              |
   | 5                              | author (developer)      | `!important` |
   | 6                              | user                    | `!important` |
   | 7                              | user-agent (browser)    | `!important` |
   | 8                              | CSS transitions         |              |

3. **Specificity**: In case of equality with an origin, the [specificity](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Specificity) of a rule is considered to choose one value or another. The specificity of the selectors are compared, and the declaration with the highest specificity wins.
4. **Scoping proximity**: When two selectors in the origin layer with precedence have the same specificity, the property value within scoped rules with the smallest number of hops up the DOM hierarchy to the scope root wins. See [How `@scope` conflicts are resolved](https://developer.mozilla.org/en-US/docs/Web/CSS/Reference/At-rules/@scope#how_scope_conflicts_are_resolved) for more details and an example.
5. **Order of appearance**: In the origin with precedence, if there are competing values for a property that are in style block matching selectors of equal specificity and scoping proximity, the last declaration in the style order is applied.

The cascade is in ascending order, meaning:

- Animations take precedence over normal values, whether declared in user, author, or user-agent styles.
- Important values take precedence over animations, whether declared in user, author, or user-agent styles.
- Transitions take precedence over important values.

> [!NOTE]
> **Transitions and animations**
>
> Property values set by animation `@keyframes` are more important than all normal styles (those with no [`!important`](https://developer.mozilla.org/en-US/docs/Web/CSS/Guides/Cascade/Specificity#the_!important_exception) set).
>
> Property values being set in a `transition` take precedence over all other values set, even those marked with `!important`.

The cascade algorithm is applied _before_ the specificity algorithm, meaning if `:root p { color: red;}` is declared in the user stylesheet (row 2) and a less specific `p {color: blue;}` is in the author stylesheet (row 3), the paragraphs will be blue.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/CSS/Guides/Cascade/Introduction. Licence: CC BY-SA 2.5, code examples CC0.
