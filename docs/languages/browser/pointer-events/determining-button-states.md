# Pointer events: Determining button states

Some pointer devices (such as mouse and pen) support multiple buttons, and the button presses can be _chorded_ (i.e., pressing an additional button while another button on the pointer device is already pressed).

To determine the state of button presses, pointer events uses the `button` and `buttons` properties of the `MouseEvent` interface (that `PointerEvent` inherits from).

The following table provides the values of `button` and `buttons` for the various device button states.

| Device Button State                                                                  | button | buttons |
| ------------------------------------------------------------------------------------ | ------ | ------- |
| Neither buttons nor touch/pen contact changed since last event                       | `-1`   | —       |
| Mouse move with no buttons pressed, Pen moved while hovering with no buttons pressed | —      | `0`     |
| Left Mouse, Touch Contact, Pen contact                                               | `0`    | `1`     |
| Middle Mouse                                                                         | `1`    | `4`     |
| Right Mouse, Pen barrel button                                                       | `2`    | `2`     |
| X1 (back) Mouse                                                                      | `3`    | `8`     |
| X2 (forward) Mouse                                                                   | `4`    | `16`    |
| Pen eraser button                                                                    | `5`    | `32`    |

> [!NOTE]
> The `button` property indicates a change in the state of the button. However, as in the case of touch, when multiple events occur with one event, all of them have the same value.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Pointer_events. Licence: CC BY-SA 2.5, code examples CC0.
