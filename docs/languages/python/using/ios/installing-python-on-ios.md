# Using Python on iOS: Installing Python on iOS

The official iOS release artefact is a framework build, distributed as an
`XCFramework`; this is the configuration described in the rest of this
document, and the only one that supports binary extension modules. Static
builds, where `libpython` and every extension module are linked directly into
the app binary, are also possible, with limitations; see
`Platforms/Apple/iOS/README.md` for details.

### Tools for building iOS apps

Building for iOS requires the use of Apple's Xcode tooling. It is strongly
recommended that you use the most recent stable release of Xcode. This will
require the use of the most (or second-most) recently released macOS version,
as Apple does not maintain Xcode for older macOS versions. The Xcode Command
Line Tools are not sufficient for iOS development; you need a *full* Xcode
install.

If you want to run your code on the iOS simulator, you'll also need to install
an iOS Simulator Platform. You should be prompted to select an iOS Simulator
Platform when you first run Xcode. Alternatively, you can add an iOS Simulator
Platform by selecting from the Platforms tab of the Xcode Settings panel.

### Adding Python to an iOS project

Python can be added to any iOS project, using either Swift or Objective C. The
following examples will use Objective C; if you are using Swift, you may find a
library like [PythonKit](https://github.com/pvieito/PythonKit) to be
helpful.

To add Python to an iOS Xcode project:

1. Build or obtain a Python `XCFramework`. See the instructions in
   `Platforms/Apple/iOS/README.md` (in the CPython source distribution) for details on
   how to build a Python `XCFramework`. At a minimum, you will need a build
   that supports `arm64-apple-ios`, plus one of either
   `arm64-apple-ios-simulator` or `x86_64-apple-ios-simulator`.

2. Drag the `XCframework` into your iOS project. In the following
   instructions, we'll assume you've dropped the `XCframework` into the root
   of your project; however, you can use any other location that you want by
   adjusting paths as needed.

3. Add your application code as a folder in your Xcode project. In the
   following instructions, we'll assume that your user code is in a folder
   named `app` in the root of your project; you can use any other location by
   adjusting paths as needed. Ensure that this folder is associated with your
   app target.

4. Create folders to store your third-party dependencies (e.g., packages you've
   installed from PyPI). You'll need a separate dependencies folder for iOS
   devices and iOS simulators. In the following instructions, we'll assume
   you've used folders named `app_packages.iphoneos` and
   `app_packages.iphonesimulator`, located in the root of your project; you
   can use any other location by adjusting paths as needed. These folders
   *should not* be associated with the app target.

5. Select the app target by selecting the root node of your Xcode project, then
   the target name in the sidebar that appears.

6. In the "General" settings, under "Frameworks, Libraries and Embedded
   Content", add `Python.xcframework`, with "Embed & Sign" selected.

7. In the "Build Settings" tab, modify the following:

   - Build Options

     * User Script Sandboxing: No
     * Enable Testability: Yes

   - Search Paths

     * Framework Search Paths: `$(PROJECT_DIR)`
     * Header Search Paths: `"$(BUILT_PRODUCTS_DIR)/Python.framework/Headers"`

   - Apple Clang - Warnings - All languages

     * Quoted Include In Framework Header: No

8. Add a build step that processes the Python standard library, and your own
   Python binary dependencies. In the "Build Phases" tab, add a new "Run
   Script" build step *before* the "Embed Frameworks" step, but *after* the
   "Copy Bundle Resources" step. Name the step "Process Python libraries",
   disable the "Based on dependency analysis" checkbox, and set the script
   content to:

```bash
set -e
source "$PROJECT_DIR/Python.xcframework/build/utils.sh"
install_python Python.xcframework app
if [ "$EFFECTIVE_PLATFORM_NAME" = "-iphonesimulator" ]; then
  APP_PACKAGES_DIR="$PROJECT_DIR/app_packages.iphonesimulator/"
else
  APP_PACKAGES_DIR="$PROJECT_DIR/app_packages.iphoneos/"
fi
rsync -au --delete "$APP_PACKAGES_DIR" "$CODESIGNING_FOLDER_PATH/app_packages"
install_site_packages Python.xcframework app_packages
```

   If you have placed your XCframework somewhere other than the root of your
   project, modify the path to the first argument.

9. Add Objective C code to initialize and use a Python interpreter in embedded
   mode. You should ensure that:

   * UTF-8 mode (`PyPreConfig.utf8_mode`) is *enabled*;
   * Buffered stdio (`PyConfig.buffered_stdio`) is *disabled*;
   * Writing bytecode (`PyConfig.write_bytecode`) is *disabled*;
   * Signal handlers (`PyConfig.install_signal_handlers`) are *enabled*;
   * System logging (`PyConfig.use_system_logger`) is *enabled*
     (optional, but strongly recommended; this is enabled by default);
   * The interpreter's home directory (`PyConfig.home`) is configured
     to point at the `python` subfolder of your app's bundle; and
   * The interpreter's module search path (`PyConfig.module_search_paths`)
     includes the `app` subfolder of your app's bundle.

   Your app's bundle location can be determined using ``[[NSBundle mainBundle]
   resourcePath]``.

### Testing a Python package

The CPython source tree contains `a testbed project` that
is used to run the CPython test suite on the iOS simulator. This testbed can also
be used as a testbed project for running your Python library's test suite on iOS.

After building or obtaining an iOS XCFramework (see `Platforms/Apple/iOS/README.md`
for details), create a clone of the Python iOS testbed project. If you used the
`Platforms/Apple` build script to build the XCframework, you can run:

```bash
$ python cross-build/iOS/testbed clone --app <path/to/module1> --app <path/to/module2> app-testbed
```

Or, if you've sourced your own XCframework, by running:

```bash
$ python Platforms/Apple/testbed clone --platform iOS --framework <path/to/Python.xcframework> --app <path/to/module1> --app <path/to/module2> app-testbed
```

Any folders specified with the `--app` flag will be copied into the cloned
testbed project. The resulting testbed will be created in the `app-testbed`
folder. In this example, the `module1` and `module2` would be importable
modules at runtime. If your project has additional dependencies, they can be
installed into the `app-testbed/Testbed/app_packages` folder (using ``pip
install --target app-testbed/Testbed/app_packages`` or similar).

You can then use the `app-testbed` folder to run the test suite for your app,
For example, if `module1.tests` was the entry point to your test suite, you
could run:

```bash
$ python app-testbed run -- module1.tests
```

This is the equivalent of running `python -m module1.tests` on a desktop
Python build. Any arguments after the `--` will be passed to the testbed as
if they were arguments to `python -m` on a desktop machine.

You can also open the testbed project in Xcode by running:

```bash
$ open app-testbed/iOSTestbed.xcodeproj
```

This will allow you to use the full Xcode suite of tools for debugging.

The arguments used to run the test suite are defined as part of the test plan.
To modify the test plan, select the test plan node of the project tree (it
should be the first child of the root node), and select the "Configurations"
tab. Modify the "Arguments Passed On Launch" value to change the testing
arguments.

The test plan also disables parallel testing, and specifies the use of the
`Testbed.lldbinit` file for providing configuration of the debugger. The
default debugger configuration disables automatic breakpoints on the
`SIGINT`, `SIGUSR1`, `SIGUSR2`, and `SIGXFSZ` signals.

---
Source: Python documentation, https://docs.python.org/3/using/ios.html. Licence: PSF License 2, examples 0BSD.
