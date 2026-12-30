# UI Events: Concepts and Usage

The UI Events API defines a system for handling user interactions such as mouse and keyboard input. This includes:

- events that are fired on specific user actions such key presses or mouse clicks. Most of these events fire on the `Element` interface, but the events relating to loading and unloading resources fire on the `Window` interface.
- event interfaces, which are passed into handlers for these events. These interfaces inherit from `Event` and provide extra information specific to the type of user interaction: for example, the `KeyboardEvent` is passed into a `keydown` event handler and provides information about the key that was pressed.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/UI_Events. Licence: CC BY-SA 2.5, code examples CC0.
