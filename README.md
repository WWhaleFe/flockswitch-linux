# flockswitch for Linux

**English** · [한국어](README.ko.md)

Share your mouse, keyboard and clipboard across computers, or move Logitech devices together with Easy-Switch.

flockswitch turns buttons of an MX Master mouse - the wheel mode-shift button, the gesture button and/or the wheel click (pressing the wheel) - into an Easy-Switch key. When you press one, every device in your group (keyboard, other mice) switches to the same Easy-Switch channel, then the mouse follows. This Logitech switching mode needs no network between the computers, so it works where Logitech Flow cannot (guest/public or locked-down networks).

This repository is the Linux version. The others live in [flockswitch-mac](https://github.com/WWhaleFe/flockswitch-mac), [flockswitch-windows](https://github.com/WWhaleFe/flockswitch-windows) and [flockswitch-android](https://github.com/WWhaleFe/flockswitch-android); all of them switch the same way and can be mixed.

> [!CAUTION]
> **Beta.** 2.0.0 was checked on a real Linux PC (Ubuntu 26.04, GNOME 50, Wayland), network sharing with a Mac included. X11 (Xorg) sessions and KDE Plasma, sway or Hyprland have not been tried yet; reports are very welcome.

> Not affiliated with Logitech. "Logitech", "MX Master", "Easy-Switch", "Bolt" and "Unifying" are trademarks of Logitech.

## Administrator permission for text, image and file sharing

Settings > **Clipboard & files** has independent **Share text clipboard**, **Share image clipboard** and **Share files** switches. Turning any of them on always asks for administrator authentication, even if it was allowed before. Turning it off is immediate and needs no authentication; the administrator's record stays in place, and the app asks again next time. Image and file sharing start off. Computers that already had clipboard sharing on keep text permission until they turn it off. Permission is local to each computer, including subs. A sub can change its own switches, but the corresponding item must also be on at the master. Images and files work with text sharing off.

IT administrators can allow all three items without the app using the commands below. Set any value to `false` to deny it, or remove `/etc/flockswitch/policy.toml` to revoke all three permissions. Turning a sharing switch off does not change this record. The folder and `policy.toml` must be root-owned and not writable by group or others (folder 755, file 644).

```sh
sudo mkdir -p /etc/flockswitch && printf 'text = true\nfiles = true\nimages = true\n' | sudo tee /etc/flockswitch/policy.toml > /dev/null
sudo chown root:root /etc/flockswitch /etc/flockswitch/policy.toml
sudo chmod 755 /etc/flockswitch
sudo chmod 644 /etc/flockswitch/policy.toml
```

## Korean/English mode on Linux

The Keyboard page has **Keep Korean/English when moving**, enabled by default and controlled by the master. Linux needs fcitx5 and `fcitx5-remote`; X11, Wayland portals and the GNOME helper all use it. ibus mode sync is unavailable. Turning a sharing switch on uses `pkexec`. If it is unavailable, an IT administrator can manage the record with the commands above; turning off still works without it.

## Network sharing in 2.1

Use any brand of mouse and keyboard, including built-in devices, on your own computers
on the same trusted private network. Open **Settings → Connection and layout**, read and
accept the notice on each computer, choose one **Master** and up to three **Subs**, enable
sharing, and pair only when both screens show the same six digits. Place the master and
subs on the 6 x 4 **Layout map** on the master (one tile per monitor: a computer with two
monitors has two tiles, and the cursor crosses at that monitor's edge); subs placed side
by side cross directly to each other (including GNOME Wayland InputCapture barriers). On the master, each paired
computer also has a switch for whether its mouse and keyboard can control other computers,
and every computer has **Pause connection** (no connecting or crossing while the pairing stays).
Subs follow the master's layout, crossing, clipboard and effect settings (key rule edits
from a sub are forwarded to the master); local edge ownership, channel assignments and
Linux setup preferences stay local.

Push against a neighbour's edge to cross; push back at the arrival edge to return.
**Ctrl+Alt+Shift+Q** returns control immediately. Use **Find connections again** if a
computer does not show up; Linux also reconnects automatically after resuming from sleep
(`login1` `PrepareForSleep`) or unlocking the screen (`ScreenSaver` `ActiveChanged`).
Network crossing never changes a Logitech hardware channel. Logitech buttons, gestures and
channel shortcuts remain available; Button switching recommends turning Easy-Switch off
while sharing. Enabling sharing gives the edges to the network. Enabling Logitech edges
again asks for confirmation and pauses network crossing, while receiving input continues.

Text, images and files each follow their own sharing switch, including between subs
through the master. The size limit is 100 MB to 1 GB (subs follow the master).
**Clipboard & files > Received files folder** changes this computer's folder, even on a sub.
The default is **Downloads/flockswitch**, or the network config's `received` folder when
Downloads cannot be resolved. Change, Open folder and Use default are available there.
Only the last 20 receipts are kept; flockswitch deletes only older copies it saved. New
receipts use a changed folder, while existing receipts stay where they were. Paste files
into another folder to keep them. On supported ports, received images can also be pasted
into folders as PNG. Linux hides that option because arboard cannot offer image/png and
file URI formats together without a separate clipboard owner; image paste into apps
continues to work. The old **What is sent** card has been removed.

**General > Theme** offers System, Light and Dark, applied immediately to every egui window
and saved in settings backups. Reset returns to System. When winit cannot report the
desktop preference, System follows the XDG appearance portal and its changes; no preference
or no portal means Dark. Screenshot mode stays dark.

Under **Keyboard → When switching OS**,
configure modifier mapping (by function, by position, or unchanged, with an editable table),
Korean/English keys, long-press Caps Lock, Hanja, navigation keys and screen capture per
OS pair and direction (Linux with Mac, Windows or Android), and open **Compare keys by
system** for a reference table; a **Details** guide next to it says what works between
which systems. A Linux receiver gets the Korean/English toggle as the Hangul key
(KEY_HANGEUL), which must be a toggle key in ibus-hangul (the default) or fcitx5-hangul.

| Session | Network send | Network receive | Clipboard | Countdown | Real hardware validation |
|---|---|---|---|---|---|
| X11 (Xorg) | X11 capture | XTest | X11 selection, held while the app runs | Yes, including network crossing delay | 2.0 has not been tested; X11 has never been tested on real hardware |
| GNOME Wayland | InputCapture with pointer + keyboard | RemoteDesktop ConnectToEIS | Through XWayland; GNOME has no data-control | XWayland when portal zones and X11 screens align; otherwise delay without drawing | 2.0.0 checked on Ubuntu 26.04 / GNOME 50 with a Mac |
| KDE / other Wayland | Unavailable, receive only | RemoteDesktop ConnectToEIS when the compositor supports it | Native data-control when offered, otherwise XWayland | Layer-shell countdown for Logitech edges; no network sender/countdown | Never tested on real hardware |

GNOME Wayland asks for **two permissions** when sharing starts: input capture and
remote desktop. The **GNOME helper extension** (below) removes both questions: after one
install and one log out and in, the system asks nothing, whatever the GNOME version, and it
answers only a program named `flockswitch`. Without it everything works as described here.
 Logitech and network edges share one InputCapture session, releasing
capture and disabling old barriers before rearming for a new owner. The Network tab's
**This computer** page shows the probe result; a problem card explains unavailable
sending or receiving. Native clipboard access on Wayland depends on the compositor;
XWayland fallback requires XWayland and its DISPLAY.

Discovery uses mDNS (`_flockswitch._tcp`, UDP 5353); paired input and clipboard travel
with authenticated TLS 1.3 (default TCP 47160), with no relay server. If discovery is
blocked, use **Add by IP**. If you use `ufw`, allow TCP 47160 and UDP 5353 only from
your trusted local subnet. See [Privacy](PRIVACY.md). Existing 0.15.0 settings, device
lists, saved button state, wheel mode and backups remain in `~/.config/flockswitch/`.


## Supported mice

flockswitch was built and tested with the **MX Master 3** and **MX Master 4**. Other Logitech mice with the same buttons (HID++ 2.0 *Change Host* and reprogrammable controls) may work but have **not been tested yet**.

## How it works

flockswitch talks HID++ directly to the Logi Bolt / Unifying receiver (or a Bluetooth-connected device) through `/dev/hidraw`:

1. It diverts the buttons you turn on (controls `0x00C4` wheel mode-shift, `0x00C3` gesture, `0x0052` wheel click) so presses come to flockswitch.
2. On a press it sends *Change Host* (feature `0x1814`) to the group devices first, then to the mouse.
3. When the devices come back, it notices the link notification and diverts the button again.

Install flockswitch on **every** computer you switch between, and pair each device to the same channel number on each computer (e.g. channel 1 = Windows PC, channel 2 = Linux PC).

## Requirements

- x86_64 or arm64, with glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36 or newer)
- systemd-logind (nearly every desktop distribution), for the udev rule that lets you open the devices
- **Tray icon**: a panel that shows StatusNotifierItem icons - KDE Plasma, Ubuntu's GNOME, Cinnamon, XFCE and most others do. Plain GNOME (e.g. Fedora) needs the *AppIndicator and KStatusNotifierItem Support* extension. Without a tray, start flockswitch from the app menu again to open its settings.
- **Korean text** in the window: a font with Hangul, e.g. `fonts-noto-cjk` (Debian/Ubuntu) or `google-noto-sans-cjk-fonts` (Fedora)
- **Keyboard shortcuts on Wayland**: a desktop portal with GlobalShortcuts (GNOME 48 or newer and KDE Plasma have one; sway's portal does not) and flockswitch in the app menu (`flockswitch.desktop`: install.sh adds it, the setup check does for Homebrew). Check: `busctl --user get-property org.freedesktop.portal.Desktop /org/freedesktop/portal/desktop org.freedesktop.portal.GlobalShortcuts version` prints a number. Without it, custom desktop shortcuts run `flockswitch switch N` and `flockswitch locate`
- **Screen-edge switching on Wayland**: nothing extra on KDE Plasma, sway or Hyprland. GNOME needs version 45 or newer and a desktop portal with input capture (`xdg-desktop-portal` 1.17+, `xdg-desktop-portal-gnome` 45+, usually already installed). Check: `busctl --user get-property org.freedesktop.portal.Desktop /org/freedesktop/portal/desktop org.freedesktop.portal.InputCapture version` prints a number. On GNOME 44 or older use an X11 (Xorg) session
- **GNOME helper extension** (GNOME on Wayland, recommended): a small GNOME Shell extension (`flockswitch@wwhalefe.github.io`) that reads the pointer and takes and injects the mouse and keyboard from inside the compositor, so the system never asks for input capture or remote control (GNOME 50 and older cannot remember the first; the second is asked again unless you tick Remember). `install.sh` and `get.sh` install it, `flockswitch setup` offers it (also for Homebrew), and the app's update keeps its files current. **Log out and in once** after installing: on Wayland GNOME only finds a new extension at login. The extension answers only a program named `flockswitch`; it is not used on X11 or other desktops, and `FLOCKSWITCH_GNOME_HELPER=0` turns it off. With it, edge switching and sharing work as on X11 (the app reads the cursor), and shaking the mouse to find the cursor works too
- The commands for each of these are under [Setting up by hand](#setting-up-by-hand); `flockswitch setup` runs them for you

flockswitch looks for these itself: in a terminal with `flockswitch setup` (see [Install](#install)), and in the app. When something is missing it sends one notification after it starts (useful on stock GNOME, where the tray icon may be what's missing; on the very first start the settings window opens on the setup check instead, once), the tray menu shows **Setup needed: N…**, and Settings → General starts with a **Setup check** card: one row per missing item with why it's needed, **Install** and **Later**, and with two or more of them **Install all**, which runs every administrator step together so your password is asked once. Install first shows exactly the commands that will run; nothing runs until you press **Run**. Commands that need administrator rights run through `pkexec`, so your desktop asks for your password; if that isn't possible (no pkexec, or you cancelled), the card shows the same commands with `sudo` and a **Copy commands** button for a terminal. What it can do:

| Item | When it's offered | What runs |
|---|---|---|
| udev rule | `/etc/udev/rules.d/70-flockswitch.rules` is missing or differs from this version's, or a device couldn't be opened | writes the rule, `udevadm control --reload-rules`, `udevadm trigger --subsystem-match=hidraw` (password); then replug the receiver or reconnect Bluetooth |
| GNOME helper extension | GNOME on Wayland, extension missing, off, or installed but not loaded yet | copies the extension into `~/.local/share/gnome-shell/extensions/` and runs `gnome-extensions enable flockswitch@wwhalefe.github.io` (no password); then log out and in once |
| Desktop portal | GNOME 45+ on Wayland without input capture, `xdg-desktop-portal` / `xdg-desktop-portal-gnome` missing or too old | `apt-get` / `dnf` / `zypper` / `pacman` installs them (password); then log out and in. GNOME 44 or older is told to use an X11 session instead |
| Korean font | the window is in Korean and no font has Hangul (`fc-list :lang=ko`) | `fonts-noto-cjk` / `google-noto-sans-cjk-fonts` / `noto-sans-cjk-fonts` / `noto-fonts-cjk` (password); the window uses it at once. Until then this card is in English |
| Tray icon | GNOME without a StatusNotifierItem host (not Ubuntu, which has one) | `gnome-shell-extension-appindicator` (password), then `gnome-extensions enable appindicatorsupport@rgcjonas.gmail.com`; log out and in |
| App menu entry | installed with Homebrew, no menu entry yet | a link in `~/.local/share/applications` (no password) |
| New version | installed with Homebrew and a newer release is out | `brew trust --formula wwhalefe/tap/flockswitch` (Homebrew 6+), `brew update`, `brew upgrade --formula wwhalefe/tap/flockswitch`, then flockswitch restarts into it (no password) |

**Later** hides an item on this computer (kept in `config.toml` as `[setup] snoozed`, not in settings backups); **Show again** brings them back. Everything printed goes to the log. Detecting reads files and asks the session bus, `fc-list` and `dpkg-query` / `rpm -q` / `pacman -Q`; it never needs a password or the network.

## Install

**One command** (one question, your password once):

```sh
curl -fsSL https://github.com/WWhaleFe/flockswitch-linux/releases/latest/download/get.sh | sh
```

It downloads the latest release for this computer (x86_64 or arm64), stops unless the file matches the release's `SHA256SUMS.txt`, puts the program in `~/.local/bin` and flockswitch in the app menu, runs `flockswitch setup` (below) and starts flockswitch. `… | sh -s -- --yes` installs without asking. Run it as yourself, not with sudo. Running it again reinstalls the latest version.

**`flockswitch setup`** lists what this computer still needs and why: the udev rule that lets flockswitch open the devices (always), and where they apply a Korean font, the tray icon extension (stock GNOME), the desktop portal for screen edges (GNOME on Wayland) and the app menu entry (Homebrew). It shows the exact commands, asks `Install these now? [Y/n]`, runs every administrator step in one `sudo` (one password; the desktop's password dialog where there is no terminal) and the rest as you, and ends with what is left, such as "log out and in" or "replug the receiver". `--yes` doesn't ask, `--dry-run` only shows, `--check` exits 1 when something is missing (`flockswitch setup --help` lists the exit codes); what runs goes to `~/.config/flockswitch/setup.log`. Run it again any time; the app's setup check (above) does the same.

With [Homebrew](https://brew.sh):

```sh
brew install --formula wwhalefe/tap/flockswitch && flockswitch setup
```

then start flockswitch from the app menu. `brew update && brew upgrade --formula wwhalefe/tap/flockswitch` updates it. A Homebrew copy never updates without asking: when a new version is out, the tray menu shows **Update available (x.y.z)…** and Settings → General offers **Update now**, which shows these commands and runs them once you press Run (with **Install updates automatically** on, a notification asks). The tap also has a macOS cask of the same name, so without `--formula` and `wwhalefe/tap/` Homebrew tries to load the cask too and stops.

On Homebrew 6 or newer, if you see `Refusing to load … from untrusted tap wwhalefe/tap` (installed with an older Homebrew), run once: `brew trust --formula wwhalefe/tap/flockswitch`

Or by hand: get `flockswitch-linux-<x86_64|aarch64>-<version>.tar.gz` from [Releases](../../releases), then

```sh
tar xzf flockswitch-linux-x86_64-<version>.tar.gz
cd flockswitch-linux-x86_64-<version>
./install.sh      # what the one command does after the download; --yes doesn't ask
```

Updates install themselves: when the daily check finds a new version (or you press **Update now**), flockswitch downloads it, checks it against the release's SHA256SUMS.txt, replaces the program in `~/.local/bin` along with its app-menu entry and icon, and restarts. Turn this off in Settings → General (`flockswitch set auto_update false`); **Check now** followed by **Update now** still installs a new version whenever you ask. It never asks for a password; if a release changes the udev rule, the setup check offers the new one. A program in a folder you cannot write to (for example `/usr/bin`) is only downloaded.

### Setting up by hand

The same commands `flockswitch setup` runs, for those who prefer to type them (`flockswitch setup --dry-run` prints the ones this computer needs):

```sh
# udev rule (always), from the unpacked release folder; with Homebrew the file is
# "$(brew --prefix)/opt/flockswitch/share/flockswitch/70-flockswitch.rules". Then replug the receiver.
sudo install -m 644 70-flockswitch.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules
sudo udevadm trigger --subsystem-match=hidraw

# Korean font (window in Korean). Fedora: google-noto-sans-cjk-fonts, openSUSE: noto-sans-cjk-fonts, Arch: noto-fonts-cjk
sudo apt-get install -y fonts-noto-cjk

# Tray icon on stock GNOME (Fedora, Debian; not Ubuntu or KDE), then log out and in
sudo dnf install -y gnome-shell-extension-appindicator      # Debian: sudo apt-get install -y …
gnome-extensions enable appindicatorsupport@rgcjonas.gmail.com

# GNOME helper extension (GNOME on Wayland): no permission questions; then log out and in once.
# From the unpacked release folder (Homebrew: "$(brew --prefix)/opt/flockswitch/share/flockswitch/gnome-extension").
mkdir -p ~/.local/share/gnome-shell/extensions/flockswitch@wwhalefe.github.io
cp gnome-extension/flockswitch@wwhalefe.github.io/* ~/.local/share/gnome-shell/extensions/flockswitch@wwhalefe.github.io/
gnome-extensions enable flockswitch@wwhalefe.github.io

# Screen edges on GNOME 45+ (Wayland) without input capture, then log out and in.
# GNOME 44 or older: choose "GNOME on Xorg" (or "Ubuntu on Xorg") on the login screen instead.
sudo apt-get install -y xdg-desktop-portal xdg-desktop-portal-gnome   # Fedora: sudo dnf install -y …

# App menu entry (Homebrew only; install.sh makes its own)
mkdir -p ~/.local/share/applications
ln -sf "$(brew --prefix)/opt/flockswitch/share/applications/flockswitch.desktop" ~/.local/share/applications/
```

On a minimal install where the settings window doesn't open: `sudo apt-get install -y libxkbcommon0 libgl1 libegl1` (Fedora: `libxkbcommon mesa-libGL mesa-libEGL`).

## Use

The tray icon's menu shows the status, turns switching on or off, checks for updates, opens a report to the developer, and opens **Settings…** - one fixed-size window with a sidebar of pages (Network: Connection and layout, Crossing, Keyboard, Clipboard & files, This computer; Logitech: Button switching, Shortcut switching, Edge switching, Devices; App: Effects, General). A page that is longer than the window scrolls inside it, and every change applies at once. The card at the foot of the sidebar shows where the mouse is (the lime dot means it is on this computer), what the network is doing and which device is the master mouse; a badge next to General shows pending Linux setup items.

- **Connection and layout**: the sharing switch (after accepting the cautions), this computer's role (master or sub, changeable while no computer is paired), pairing with the matching six digits, nearby computers and adding one by IP, the paired computers (link and delay, a master-only switch for using that computer's mouse and keyboard on the others, **Pause connection**, **Unpair**), **Find connections again** (Linux also reconnects automatically after sleep or screen unlock), and the **Layout map** (6 x 4 grid on the master, one tile per monitor: click a tile then an empty cell; subs placed side by side cross directly to each other; subs see it locked). Linux session support status and any problem box appear here too.
- **Crossing**: the wait before crossing (with the countdown chosen in Effects), crossing only while Ctrl is held, showing the cursor on arrival, and the return shortcut Ctrl+Alt+Shift+Q.
- **Keyboard** (**When switching OS**): for each pair of systems and direction (Linux with Mac, Windows or Android), modifier matching (by function, by position, or unchanged) with an editable mapping table, sender Korean/English keys and receiver key, long-press Caps Lock, Hanja, navigation keys and screen capture. A sub's edit goes to the master. **Compare keys by system** shows a reference table, and the **Details** guide says what works between which systems and what does not cross (the toggle reaches a Linux receiver as the Hangul key, KEY_HANGEUL).
- **Clipboard & files**: independent text, image and file switches with administrator approval, sharing between subs, a configurable temporary received files folder with the last receipt, and transfer progress.
- **This computer**: the role (changed in Connection and layout), name, port, IP addresses and device ID.
- **Button switching**: on/off, and per button (wheel mode-shift, gesture, wheel click - several can be on): the channel it goes to - one channel, chosen on each computer since settings are kept per computer; this PC's own channel is shown but cannot be chosen. The gesture button can also switch by holding it and moving the mouse up, down, left or right, each direction with its own channel. With the wheel mode-shift button switching, **Restore the wheel mode on return** (on by default, `set keep_wheel_mode`) puts the wheel back to the ratchet or free-spinning mode it had on this computer when the mouse comes back: on a device where flockswitch has not taken the button yet (just after the mouse arrives there, e.g. on Android), a press flips the wheel instead.
- **Shortcut switching**: on X11, keyboard shortcuts, one per channel (Ctrl+Alt+1 / 2 / 3 until you change them), pressed on any keyboard. The ⓘ beside the title (and beside the find-the-cursor shortcut) lists which combinations work: Ctrl and/or Alt with a number or letter (Shift may be added), or an F key; the desktop's own combinations and ones another app has taken cannot be used, and the row says so. **On Wayland** they go through the system's shortcut service: see [Find the cursor and shortcuts on Wayland](#find-the-cursor-and-shortcuts-on-wayland).
- **Edge switching**: rest the cursor against an outer edge of the screen for a moment (0.3 to 2 s, your choice) and the group and the master mouse go to the channel set for that side. No network: each computer watches its own screen, so turn it on on every computer and give each side the channel of the computer that stands there. While it waits an effect runs down near the cursor (configured in Effects: ring, semicircle, bar, pulse, laser, vortex, scan, liquid or random). Each effect keeps its own colour and size, and the ring, semicircle and bar their own direction (the ring and semicircle can also shrink away instead); **Random** picks an effect each time, in that effect's colour and size, with a random direction and shrink-away where it has them. You can require Ctrl to be held. When the mouse comes back, the cursor appears at the edge it left by (X11). The corners do not count, and with several displays an edge that continues onto another display does not switch. Works on X11 and, in its own way, on Wayland: see [Screen edges on Wayland](#screen-edges-on-wayland).
- **Devices**: the master mouse, and the devices that move along (Bolt, Unifying and Bluetooth devices can be mixed; devices on another computer are listed too).
- **Effects**: countdown style, colour, size and direction; haptics on a mouse with a motor, currently the MX Master 4 (a summary and the **Haptics Settings…** window: on/off, strength, a pulse as the mouse leaves and one when it is back, each with its own waveform or random, rising or even pulses at an edge, and **Test** to try them); find the cursor (a pulse ring, radar, spotlight or random effect in the colour and size you choose, from a shortcut, on arrival from another computer, with `flockswitch locate`, or by shaking the mouse for 0.5 to 2 s without a pause, optionally only while Ctrl, Alt or Shift is held; on X11 it needs a compositor, and on Wayland shaking is not available, see [below](#find-the-cursor-and-shortcuts-on-wayland)).
- **General**: at the top the Linux setup check card when something is missing (above), language (Korean or English), start at login, updates (check for a new version, install it automatically, or **Update now** whenever a newer version is known, using self-replace, Homebrew confirmation, or download-only as appropriate), settings backup (below), report to the developer, reset settings, and uninstall.

Linux has no Logi Options+, so no button has to be set aside first. If you use **Solaar**, give the buttons you turn on in flockswitch no Solaar setting or rule; both apps can stay installed otherwise. When flockswitch quits or a button is turned off, the button is put back exactly as it was.

Command line: `flockswitch help` (`setup`, `list`, `switch <N>`, `locate`, `set <key> <value>`, `run`, `quit`).

Settings live in `~/.config/flockswitch/`.

**Settings backup** (General tab): **Save** writes the current settings to `~/Documents/flockswitch/flockswitch-settings-<computer>-<date-time>.toml` (the Documents folder is `$XDG_DOCUMENTS_DIR` where set), **Load…** lists the files there, newest first, and after you confirm replaces every setting with the chosen file's, **Manage…** lists them with **Rename** and **Delete** (to the Trash with `gio trash`, or deleted for good where there is none), and **Open folder** shows the folder. The folder holds up to 10 files (the card shows how many, e.g. 3/10); with 10, Save writes nothing and says so until some are renamed away or deleted. The file is the same TOML the Windows and macOS versions write, so a file from either loads here: settings Linux does not have are skipped, missing ones keep their defaults, and a file that is not valid settings is refused with the reason. Channels are set per computer, so check them after loading another computer's settings.

### Screen edges on Wayland

No app may read the cursor on Wayland, so flockswitch picks what the desktop offers when it starts, logs it (`edge backend: …` in `~/.config/flockswitch/flockswitch.log`) and shows it on the edges page:

| Session | How the edges are watched | What you do once |
|---|---|---|
| X11 (Xorg), any desktop | reads the cursor, as before | nothing |
| KDE Plasma, sway, Hyprland and other wlroots desktops (Wayland) | a transparent strip one pixel wide along each edge that has a channel (wlr-layer-shell) | nothing |
| GNOME (Wayland) with the [helper extension](#requirements) | the extension reads the cursor, as on X11; no system question | install it once and log out and in |
| GNOME 45 or newer (Wayland) | the desktop portal's input capture: a barrier on each edge that has a channel; when the cursor pushes against it the system hands the cursor to flockswitch until it switches or you move back in | allow input capture when the system asks. GNOME 51 remembers the answer; GNOME 45 to 50 ask each time flockswitch starts (45 to 48 also when the edges with a channel or the displays change) |
| GNOME 44 or older, or a compositor with neither (e.g. Weston) | not available: the edges page says why | choose an X11 session on the login screen |

On Wayland the cursor is not put back at the edge it left by (no app may move it). The countdown is drawn on KDE, sway and Hyprland, and on GNOME through XWayland when its screen layout matches the desktop's (otherwise the wait runs without it; the haptic pulses work everywhere). The strips take the clicks on the outermost row of pixels of those edges. With "only while Ctrl is held": on GNOME press Ctrl once the cursor is at the edge (the system does not report keys pressed before); on the layer-shell desktops a strip briefly takes the keyboard while the cursor rests on it to see Ctrl (for at most 1.5 s without Ctrl, and never while you type). `FLOCKSWITCH_EDGE_BACKEND=layer-shell`, `input-capture`, `gnome-helper` or `none` forces a way, for testing. With the helper extension the cursor is put back at the edge it left by, as on X11.

### Find the cursor and shortcuts on Wayland

No app may follow the cursor on Wayland, but one learns where it is while it is over its own surface. So for the moment the highlight shows (about a second, 2 s at most), flockswitch puts a transparent surface that takes the pointer over every screen, reads the position there and follows it, then takes it away:

| Session | How the position is read | Brought up by |
|---|---|---|
| X11 (Xorg), any desktop | reads the cursor, as before | the shortcut, arrival from another computer, shaking, `flockswitch locate` |
| GNOME (Wayland) | a transparent window through XWayland over every screen, when XWayland's screens line up with the displays (as for the edge countdown) | the shortcut (through the system), arrival, `flockswitch locate` |
| KDE Plasma, sway, Hyprland (Wayland) | a transparent layer-shell surface on each output | the same |

While the highlight shows, the first click lands on that surface and only ends it (that click goes no further); typing is not affected. Shaking the mouse needs the cursor all the time and works on X11 only. `flockswitch locate` asks the running flockswitch to show it (finding the cursor must be on), for a custom desktop shortcut.

The keyboard shortcuts (the channels' and the find-the-cursor one) go through the system's shortcut service, the desktop portal's GlobalShortcuts. flockswitch asks for them with the keys from the settings (Ctrl+Alt+1 / 2 / 3 and Ctrl+Alt+L until you change them); the system asks you once in its own window and then keeps the keys you approved under flockswitch's app id, so after that you change them in the system's keyboard settings (**Change keys in the system…** on the Shortcuts page opens them where the portal is version 2). The page shows the key the system uses under each shortcut, in amber where it is not the one chosen there. Turned down: changing a shortcut or restarting flockswitch asks again. The portal allows shortcuts only for apps in the app menu (`flockswitch.desktop`). Where the desktop has no such service (sway, older GNOME) or it was turned down, the page lists commands for the desktop's own custom shortcuts: `~/.local/bin/flockswitch switch 1` (`2`, `3`) and `~/.local/bin/flockswitch locate`; the running flockswitch acts at once. The log lines start with `locate:` and `shortcuts:`.

## Uninstall

Run `./uninstall.sh` from the downloaded folder. It puts the buttons back to normal, removes start-at-login and the settings, then the program, the app menu entry, the GNOME helper extension and the udev rule.

Installed with Homebrew: run `flockswitch uninstall`, then `brew uninstall --formula wwhalefe/tap/flockswitch`, and remove the udev rule and menu entry as `brew info --formula wwhalefe/tap/flockswitch` shows.

## Privacy

flockswitch talks to the Logitech devices connected to this PC. Its only internet connection is to GitHub, to see whether a newer version exists (at start and once a day; turn it off in Settings → General) and to download it, by itself or when you press the button; nothing about you or your devices is sent. "Report to the developer" opens your own mail app, so you see everything before sending. (A port on `127.0.0.1` is held only to stop a second copy from running; nothing is sent or received on it.)

## If something does not work

Open a [problem report](../../issues/new/choose) with:

- the output of `flockswitch list`
- your distribution, desktop (GNOME, KDE, …) and session (X11 or Wayland), and how the devices connect (Bolt / Unifying / Bluetooth)
- `~/.config/flockswitch/flockswitch.log`

"No permission to use the devices" in the settings window means the udev rule is missing: install it with `flockswitch setup` or from the setup check on the General tab, then replug the receiver.

## Status

Tried on real hardware: Ubuntu 26.04, GNOME 50, Wayland session.

| Feature | Status |
|---|---|
| Switching with the mouse button | works |
| Screen edges on GNOME Wayland (input capture portal) | works |
| Find the cursor on GNOME Wayland (through XWayland) | works |
| Keyboard shortcuts on GNOME Wayland (GlobalShortcuts portal) | works |
| Setup check | works |
| Updating a Homebrew install | works |
| GNOME helper extension (edges, sharing and find the cursor without permission questions) | implemented, not tried on real hardware yet |
| Screen edges and find the cursor on KDE Plasma, sway, Hyprland (layer shell) | implemented, not tried yet |
| X11 (Xorg) session: edges, find the cursor, shortcuts | implemented, not tried yet |

## Build

```sh
sudo apt install libudev-dev pkg-config   # Fedora: systemd-devel pkgconf
cargo build --release                      # target/release/flockswitch
```

Everything else (Wayland, X11, OpenGL, D-Bus, libei) is loaded at run time or talked to in pure Rust, so no other development packages are needed.

## Before you push

The pre-push hook (`.git/hooks/pre-push`, which calls `scripts/pre-push.sh`) mirrors CI as far as a Mac can: the Cargo.lock check, `scripts/check-linux.sh --all-targets` (cargo check for Linux in a scratch copy under `target/`, recreated when missing), `scripts/test-host.py` (the logic modules' tests on the host) and the netcore tests. Pushing tags only runs the lock check. In an emergency, `FLOCKSWITCH_SKIP_PREPUSH=1 git push`.

## License

MIT

For network sharing with ufw, run `sudo ufw allow 47160/tcp` and `sudo ufw allow 5353/udp` (mDNS).
