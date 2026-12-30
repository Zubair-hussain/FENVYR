# Event: explicitOriginalTarget property

> This is not standard.

The read-only **`explicitOriginalTarget`** property of the `Event` interface returns the non-anonymous original target of the event.

If the event was retargeted for some reason other than an anonymous boundary crossing, this will be set to the target before the retargeting occurs.

For example, mouse events are retargeted to their parent node when they happen over text nodes (see [Firefox bug 185889](https://bugzil.la/185889)), and in that case [`currentTarget`](https://developer.mozilla.org/en-US/docs/Web/API/Event/currentTarget) will show the parent while this property will show the text node.

This property also differs from [`originalTarget`](https://developer.mozilla.org/en-US/docs/Web/API/Event/originalTarget) in that it will never contain anonymous content.

## Value

Returns the `EventTarget` object, or null if there isn't one.

## Example

This property can be used with `<command>` to get the event details of the original object calling the command.

```js
function myCommand(ev) {
  alert(ev.explicitOriginalTarget.nodeName); // returns 'menuitem'
}
```

```xml
<xul:command id="my-cmd-anAction" oncommand="myCommand(event);"/>

<xul:menulist>
  <xul:menupopup>
    <xul:menuitem label="Get my element name!" command="my-cmd-anAction"/>
  </xul:menupopup>
</menulist>
```

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/Event/explicitOriginalTarget. Licence: CC BY-SA 2.5, code examples CC0.
