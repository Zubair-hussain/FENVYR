# Notification: maxActions static property

The **`maxActions`** read-only static property of the `Notification` interface returns the maximum number of actions that can be displayed in a notification.

## Value

An integer.

## Description

Notification actions are buttons or controls that appear within [persistent notifications](https://developer.mozilla.org/en-US/docs/Web/API/Notifications_API#persistent_and_non-persistent_notifications).
Actions are set using the [`actions`](https://developer.mozilla.org/en-US/docs/Web/API/ServiceWorkerRegistration/showNotification#actions) option of the second argument of the `showNotification()` method.

Browsers typically limit the maximum number of actions they will display for a particular notification.
The `maxActions` property returns that limit, which is the maximum number of elements in the `Notification.actions` array that will be respected by the user agent.

## Examples

### Log the maximum possible number of actions

The following snippet logs the maximum number of supported actions.

```js
const maxActions = Notification.maxActions;
console.log(
  `This device can display at most ${maxActions} actions on each notification.`,
);
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Notification/maxActions_static. Licence: CC BY-SA 2.5, code examples CC0.
