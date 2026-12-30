# platform ---  Access to underlying platform's identifying data: Android platform

**`android_ver(release="", api_level=0, manufacturer="", \`**

                          model="", device="", is_emulator=False)

   Get Android device information. Returns a `collections.namedtuple`
   with the following attributes. Values which cannot be determined are set to
   the defaults given as parameters.

   * `release` - Android version, as a string (e.g. `"14"`).

   * `api_level` - Major component of the API level, as an integer (e.g. `34`
     for Android 14). To get the API level which Python was built against, see
     `sys.getandroidapilevel`.

   * `manufacturer` - [Manufacturer name](https://developer.android.com/reference/android/os/Build#MANUFACTURER).

   * `model` - [Model name](https://developer.android.com/reference/android/os/Build#MODEL) –
     typically the marketing name or model number.

   * `device` - [Device name](https://developer.android.com/reference/android/os/Build#DEVICE) –
     typically the model number or a codename.

   * `is_emulator` - `True` if the device is an emulator; `False` if it's
     a physical device.

   Google maintains a [list of known model and device names](https://storage.googleapis.com/play_public/supported_devices.html).

   New in version 3.13

---
Source: Python documentation, https://docs.python.org/3/library/platform.html. Licence: PSF License 2, examples 0BSD.
