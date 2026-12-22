# Day Showcase

The catalog app for [Day](https://daybrite.dev): every implemented piece behind a native
navigation host, from one Rust codebase, rendered with the platform's own widgets on Mac, iPhone,
Android, Windows, Linux, HarmonyOS, and the web. The switch on the Controls page is a `UISwitch`
on iPhone, a `MaterialSwitch` on Android, and an `NSSwitch` on a Mac.

<p align="center">
  <kbd><img src="https://showcase.daybrite.dev/gallery/macos-appkit/light/controls-disabled.png" width="760" alt="The Controls page on macOS"></kbd>
</p>

## Run it in one command

Install the `day` CLI, then let it clone, build, and launch the app for your desktop:

```sh
cargo install day-cli
day launch --git https://github.com/daybrite/Day-Showcase.git
```

`day doctor` lists what your platform's toolkit needs and prints the install command for anything
missing. The launch prints where it put the checkout, so you can open the code and change it.

No Rust toolchain handy? The latest release downloads and runs itself. On macOS and Linux:

```sh
curl -fsSL https://github.com/daybrite/Day-Showcase/releases/latest/download/launch.sh | bash
```

On Windows, in PowerShell:

```powershell
irm https://github.com/daybrite/Day-Showcase/releases/latest/download/launch.ps1 | iex
```

Each script picks the build for the machine it is on, prints what it is about to download, and
asks before doing it. The [releases page](https://github.com/daybrite/Day-Showcase/releases) has
the rest: the iOS `.ipa`, the Android `.apk` and `.aab`, the HarmonyOS `.hap`, checksums, and an
SBOM beside every package. The web build runs at
[showcase.daybrite.dev/webapp](https://showcase.daybrite.dev/webapp/).

## What is in it

Recent framework examples:

- **Menus & dialogs → Sharing:** a native share chooser with app actions and a received-text
  readout. On Android, share text or a web link to Day Showcase from another app.
- **List → Options → Inset grouped:** compare the native grouped style with the plain list,
  including section headers, selection, and row reordering.
- **Controls → Composed** shows custom artwork on a native button. Press it to
  check the shared count and the press, hover and focus feedback.
- **Stack** uses the Navigation Title preference when opening the first detail.
  Push a second detail to see the default compact title on mobile.
- **Stack → Arm 3 Back presses:** an app-level Back handler with a persistent test bar. Pushed
  pages and covers handle Back before the app counter; the fullscreen cover also has its own
  Dismiss toolbar action on iOS. On Android, try the system Back gesture as well as the test bar.

`dayscript/system-back.yaml` and `dayscript/list-options.yaml` exercise these navigation and
list behaviors. These examples require the matching Day changes when building from a checkout;
use `day launch --patch-local ../day -t macos-appkit` until those APIs are published.

More than fifty screens in eight groups, each a working demo of the pieces it names: an overview;
the controls (a catalogue of every control Day ships, text, text editing, date and time, focus, keyboard);
layout, grid and collections; navigation and window chrome; data (list, tree, model, query); graphics and
media (canvas, charts, animation, resources, video, Lottie, map, PDF, web view); the platform (device and
sensors, network and HTTP, notifications and badge, push notifications, speech, sound and
haptics, files and storage, security); and
the app's own tooling (localization, scripting, tweaks, benchmark, crash reporting). A page whose
central feature a platform cannot run is left out of that platform's sidebar; a section a
platform cannot run stays, with a note.

<p align="center">
  <kbd><img src="https://showcase.daybrite.dev/gallery/ios-uikit/iphone/light/home.png" width="200" alt="The home list on iPhone"></kbd>
  <kbd><img src="https://showcase.daybrite.dev/gallery/ios-uikit/iphone/light/textfields.png" width="200" alt="Text fields on iPhone"></kbd>
  <kbd><img src="https://showcase.daybrite.dev/gallery/ios-uikit/iphone/light/canvas.png" width="200" alt="Canvas and shapes on iPhone"></kbd>
  <kbd><img src="https://showcase.daybrite.dev/gallery/ios-uikit/iphone/light/tree.png" width="200" alt="The tree piece on iPhone"></kbd>
</p>

- **Controls, Text, Text areas, Focus, Keyboard.** Buttons, toggles, sliders, pickers, and fields, each bound
  two ways to a signal; styled text, selection, editing, and live syntax highlighting; key
  events on a canvas, a focusable row, and a field that walks its suggestions.
- **Canvas, Animation, Grid, Layout.** Paths, gradients, transforms, and gestures on a
  native drawing surface, next to the layout containers. Layout includes sliders that resize
  and move one shape in place, with live dimensions and a Reset button. Animation includes 1–250 glass marbles
  with randomized launches and collisions against all four canvas edges. The native frame clock
  drives fixed-step physics; minimum/maximum/average callback FPS uses a rolling two-second window,
  excludes paused intervals, and starts fresh on each bounce, count change, or Reset. Marbles move
  independently (no inter-ball collisions), and frame requests stop when they settle.
- **Collections.** Select tiles in a library of 24,000 generated patterns. Switch between
  Grid, Mosaic and Mixed to compare an adaptive grid, a custom layout and a series of sections.
  Each set of 30 has a pinned heading. Drag a tile onto another to change the order
  for this session. Selection follows the pattern. To exercise a native Chromium
  drag, run `DAY_WEB_DRIVER="node $PWD/tests/drag-drop-web.mjs" day launch -t web-dom --script dayscript/collection-reorder.yaml`
  with Playwright installed. Jump to either end and watch the count of live cells. The [walkthrough](dayscript/collections.yaml)
  runs all three layouts. This page needs the collection API in the sibling Day checkout until
  that API is published.
- **List, Feeds, Tree, Tabs, Pager, Stack, Refresh.** The native recycling list and outline, a
  timeline that follows its newest entry, a list whose rows download pictures, tab, pager and
  stack navigation, a fullscreen cover with half, large and locked sheets, and pull to refresh.
- **Menus & dialogs, Toolbars, Settings.** The platform's own chrome, including the shared
  Settings and About surface: a Settings window and an About window on the desktop, a Settings
  section on a phone, with Day's appearance and language rows, the starred pages, and a
  Diagnostics group that names the toolkit, OS, device, app id, locale and lifecycle phase.
- **Model, Query, Localization, Resources, Date & time.** Observable models over SQLite, live
  queries, four languages switched at runtime, typed resources, and native date pickers.
- **Device & sensors, Location, Platform services, Security, Sign-in, Media, Web view, Tweaks, Crash
  reporting.** Battery, connectivity, live accelerometer traces, local and push notifications,
  permissions, the keychain and the biometric prompt, OpenID Connect sign-in through the system's
  auth browser with passkeys, Sign in with Apple and Google, a media player, the system web view,
  per-platform widget tweaks, and a crash report you can trigger on purpose.
- **PDF.** A document viewer that draws the same pages on every platform, the web included,
  with one renderer written in Rust. It opens on a bundled five-page tour of embedded fonts,
  photographs, transparency, gradients and links, and the Open button shows any other PDF.

Every screen is translated into English, French, Arabic, and Simplified Chinese. Switching the
language at runtime lays every screen out again, mirrored for Arabic.

<p align="center">
  <kbd><img src="https://showcase.daybrite.dev/gallery/macos-appkit/light-ar/localization.png" width="360" alt="The Localization page in Arabic on macOS"></kbd>
  <kbd><img src="https://showcase.daybrite.dev/gallery/macos-appkit/dark/home.png" width="360" alt="The home page in dark mode on macOS"></kbd>
</p>

## The same code on every platform

The app is also Day's own integration test. `dayscript/walkthrough.yaml` drives every screen on
every target, in both themes and all four locales. `dayscript/layout-reactive.yaml` separately
checks disclosure groups, resizing, translation controls, and reset on the Layout page. The captures form the
[gallery](https://daybrite.dev/gallery/Day-Showcase/) on daybrite.dev.

To test independent Android windows, install Showcase in English on an Android test device
and connect it with USB debugging enabled. With `adb` and `javac` on `PATH`, use the
serial from `adb devices` and the path to an Android SDK with a platform and build tools installed.

```sh
python3 scripts/test-android-window-navigation.py --device "$ANDROID_SERIAL" --sdk "$ANDROID_HOME"
```

The test opens a second window from Showcase's toolbar, switches between the two Android
tasks, and checks that a link to the primary window preserves the second window's history.

| Windows · XAML | Linux · GTK | Linux · Qt |
|:---:|:---:|:---:|
| <kbd><img src="https://showcase.daybrite.dev/gallery/windows-winui/light/list.png" width="300" alt="List on Windows"></kbd> | <kbd><img src="https://showcase.daybrite.dev/gallery/linux-gtk/light/list.png" width="300" alt="List on GTK"></kbd> | <kbd><img src="https://showcase.daybrite.dev/gallery/linux-qt/light/list.png" width="300" alt="List on Qt"></kbd> |

| Web · DOM | Android · Material | HarmonyOS · ArkUI |
|:---:|:---:|:---:|
| <kbd><img src="https://showcase.daybrite.dev/gallery/web-dom/light/menus.png" width="300" alt="Menus and dialogs in the browser"></kbd> | <kbd><img src="https://showcase.daybrite.dev/gallery/android-material/phone/light/menus.png" width="150" alt="Menus and dialogs on Android"></kbd> | <kbd><img src="https://showcase.daybrite.dev/gallery/harmony-arkui/phone/light/menus.png" width="150" alt="Menus and dialogs on HarmonyOS"></kbd> |

## Build from a clone

Day compiles one toolkit backend per binary, so name a target when you build or launch. Every
target the app ships is listed in `Day.toml`.

```sh
day doctor                       # toolchains present and missing, with fixes
day launch -t macos-appkit       # build + run
day launch -t ios-uikit          # needs a booted Simulator
day launch -t android-material        # needs a JDK and a running emulator or device
day launch -t web-dom            # serves the WebAssembly build locally
```

Run the walkthrough on one target, or the full capture matrix:

```sh
day launch -t macos-appkit --script dayscript/walkthrough.yaml
day launch -t macos-appkit --script dayscript/walkthrough.yaml \
  --themes "light dark" --locales "en fr ar zh-CN"
```

Captures land under `build/day/screenshots/<target>/<variant>/`. The other flows in `dayscript/`
exercise window management, the clipboard round trip, and crash reporting.

### Fixture mode

The Images, Feeds, Pager, Stack, Gestures and Styles pages download pictures from NASA's Image
and Video Library, and the Media page streams a NASA video, so what a scripted run captures
depends on the network. Fixture mode serves them from copies bundled in `resource/assets/nasa/`:

```sh
day launch -t macos-appkit --env SHOWCASE_FIXTURES=1 --script dayscript/walkthrough.yaml
```

With `SHOWCASE_FIXTURES=1`, the app answers every request for a library picture with its bundled
copy, whatever size it asks for, and the Media page plays a six-second clip of its video from the
bundle. The walkthrough's steps gated `only_on: [env:SHOWCASE_FIXTURES]` then check that a
download arrives and decodes and that the clip loads and pauses. `--env` reaches the app on every
target; on the web, `day launch` passes it in the page address. Without the variable, the app
loads the pictures and the video from the network. `resource/assets/nasa/README.md` lists the
source and credit of each file.

To build against a local `day` checkout instead of the published Day crates, let the CLI write and
verify the patch table. [Developing Day and an app together](https://daybrite.dev/docs/local-development)
covers the workflow of changing a `day` crate and its showcase demonstration in one sitting:

```sh
day patch --local /path/to/day
```

### CI and framework updates

Pushes to Showcase's `main` branch test against Day's `main` so framework APIs and their
demos can land together. CI resolves the Day commit once per run and uses its CLI.
Pull requests (including Dependabot's daily grouped updates), version tags and release
events use the checked-in crates.io lock and its matching published CLI. The nightly build
tests the newest compatible published Day crates and separately compiles the workspace
against the checked-in release lock. Manual branch runs use the checked-in
lock by default and can select Day's main branch with **day-main**.

To refresh the release lock locally, run `cargo update` followed by `cargo metadata --locked`
in a clean checkout without a `day patch` override. Review the lockfile changes alongside
the test results before tagging a release. When a Showcase example uses a new Day API, land the framework change first. Publish the Day crates containing it before refreshing the Showcase release lock. The scheduled build also needs that published API.

Hosted Windows runners have no audio output, so `dayscript/speech.yaml` exercises Speak/Stop
without asserting successful playback on WinUI. On a Windows desktop with an installed voice
and working audio output, check native playback and the cancellation callback explicitly:

```sh
day launch -t windows-winui --script dayscript/speech-playback.yaml
```

## Inside the code

- `src/lib.rs` is `root()`: the typed-route navigation host and the `Section` list every screen
  hangs off.
- `src/pages/` has one module per screen, named after the subsystem it demonstrates.
- `swiftui/` is the Swift package whose views the SwiftUI page embeds on Apple platforms, with
  typed Rust constructors generated at build time.
- `resource/locales/` carries the Fluent strings for `en`, `fr`, `ar`, and `zh-CN`.
- `store/<locale>/` holds the App Store and Google Play copy; `day store stage` generates the
  fastlane trees a release uploads, and `day lint` holds the text to each store's limits.
- `platform/` holds app-owned Apple host sources and any native resource customizations. Day generates the build projects under `build/`.

Day Showcase code is licensed under Apache-2.0. Its Fluent translations are licensed under [Creative Commons Attribution 4.0 International](https://creativecommons.org/licenses/by/4.0/).


The native Query page opens and seeds its database on `DatabaseWorker`, evaluates search,
FTS and geographic filters on that queue, and publishes owned results to the UI. Star edits
perform their read-modify-write on the same queue. `dayscript/query-worker.yaml` checks the
asynchronous query lifecycle and selection; it waits for row identity when successive searches
have the same result count. The web Query demo retains its in-memory model.

### Network lab

The Network page has one isolated `day-part-http::Session`. Select Native or the optional
reqwest provider (enabled in this app on supported native targets), then use the same HTTP or
WebSocket controls with interception on or off. HTTP supports editable methods, URLs, bodies,
JSON request headers, idle timeouts, streaming download/upload presets and cancellation.
The simulation section controls per-transfer speed, seeded failure rate, pause and offline state.
Desktop uses two columns; narrower windows stack the same controls. An animated chart shows
real/simulated upload/download payload rates over the last 30 seconds.

Native defaults talk to the in-app loopback server; web HTTP uses the dev server's same-origin
endpoint. Browser WebSockets require a user-supplied reachable server or the simulated echo.
The reqwest selector is omitted on browser and HarmonyOS builds. These counters cover only
this page's HTTP session, not other frameworks or all device traffic. `dayscript/network.yaml`
exercises native/reqwest HTTP, real and simulated WebSockets, failures and paused cancellation;
the app CI selects it explicitly.


## Generated native projects

Use a Day CLI with automatic native project generation; Apple builds require **Xcode 27
or newer**. Xcode project documents, Android Gradle files, and HarmonyOS hvigor files are
created under `build/` by `day prepare`, `day build`, and `day launch`. Open the selected
project with `day open -t <target>`; edits to generated files are disposable. Apple Swift
sources, plists and `.xcconfig` files, and any Android resource overlays, remain app-owned
under `platform/`. For additional native configuration, use
`day project add-target <target> --persist-native-project` to create a persistent override.

## Maps

The Maps page shares camera and annotations across MapLibre and Apple Maps on iOS/macOS,
and MapLibre and Google Maps on Android. Other targets use MapLibre. Basemap style and
label-language controls apply to MapLibre; native providers use their SDK settings.

Apple Maps uses the system MapKit framework with no API key. Google Maps uses SDK 20.0.0
and requires Google Play services, Android API 23 or later, and a Google Cloud project
with billing and Maps SDK for Android enabled. Set `com.google.android.geo.API_KEY` in
`platform/android/AndroidManifest.xml` to a key restricted to this app's package and signing
certificate, then rebuild. The checked-in value is empty: the page shows a localized setup
message until configured. Keep developer credentials out of source control.

`dayscript/map.yaml` covers the common camera controls and switching to the native provider
and back. Google map imagery requires credentials; its missing-key fallback can still be
exercised without them. See the [map crate documentation](https://github.com/daybrite/day-piece-map) for
the common API and provider-specific options.

The Network page also demonstrates `AsyncData`: retained content during refresh and failure, cancellation, and clearing content when the source changes. An editable field makes subtree preservation visible. Run `dayscript/async-data.yaml` to verify refresh success, refresh failure, and source changes.
