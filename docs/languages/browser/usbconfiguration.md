# USBConfiguration

> This is experimental.

The `USBConfiguration` interface of the [WebUSB API](https://developer.mozilla.org/en-US/docs/Web/API/WebUSB_API) provides information about a particular configuration of a USB device and the interfaces that it supports.

## Constructor

- `USBConfiguration()` (experimental)
  - : Creates a new `USBConfiguration` object which contains information about the configuration on the provided `USBDevice` with the given configuration value.

## Instance properties

- `USBConfiguration.configurationValue` (read-only) (experimental)
  - : Returns the configuration value of this configuration. This is equal to the [`bConfigurationValue`](https://www.beyondlogic.org/usbnutshell/usb5.shtml#ConfigurationDescriptors) field of the configuration descriptor provided by the device defining this configuration.
- `USBConfiguration.configurationName` (read-only) (experimental)
  - : Returns the name provided by the device to describe this configuration. This is equal to the value of the string descriptor with the index provided in the [`iConfiguration`](https://www.beyondlogic.org/usbnutshell/usb5.shtml#ConfigurationDescriptors) field of the configuration descriptor defining this configuration.
- `USBConfiguration.interfaces` (read-only) (experimental)
  - : Returns an array containing instances of the `USBInterface` describing each interface supported by this configuration.

---
Source: MDN Web Docs by Mozilla and contributors, https://developer.mozilla.org/docs/Web/API/USBConfiguration. Licence: CC BY-SA 2.5, code examples CC0.
