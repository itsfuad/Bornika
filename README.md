# Bornika: Bangla Phonetic IME for Linux (IBus)

Bornika is a lightweight, secure, pure-Rust background Input Method Editor (IME) for Linux. Designed natively for modern desktop systems (like Fedora running Wayland and GNOME), it allows typing Bangla phonetically using a standard QWERTY layout.

By connecting directly to the **IBus (Intelligent Input Bus)** framework over the system's private D-Bus socket, Bornika runs entirely in user space without requiring root privileges or installing heavy C development libraries.

---

## Key Features

* **Complete Avro Phonetic Support:** Fully supports all standard phonetic combinations (e.g., `kotha` $\rightarrow$ `কথা`, `kOtha` $\rightarrow$ `কোথা`, `rri` $\rightarrow$ `ঋ`, `S` $\rightarrow$ `শ`, `Sh` $\rightarrow$ `ষ`, `borrd` $\rightarrow$ `বর্ড`).
* **Wayland & X11 Native:** Native compatibility across all window servers by leveraging the IBus system service.
* **Pure Rust Architecture:** Built using `tokio` and `zbus` to connect directly over D-Bus. No dynamic link bindings (`libibus-devel`, `glib2-devel`) are required to compile.
* **On-the-Fly Toggle:** Press **`Super + Space`** within any active text input to toggle between English and Bangla phonetic modes.
* **Real-time Composition Styling:** Displays uncommitted text inline with a composition underline, guaranteeing native visual feedback in modern editors (like VS Code, Chrome, Firefox, and GTK text fields).
* **Composition Controls:** Press **`Escape`** to cancel uncommitted text or **`Tab`** to commit it without adding a space or changing focus. With no composition, both keys pass through normally; **`Shift + Tab`** remains available for backward focus navigation.
* **Composition Editing:** **`Left` / `Right`** move through the original phonetic input; **`Home` / `End`** move to its boundaries. Typing inserts at the cursor, **`Backspace`** removes the preceding input character, and **`Delete`** removes the following one. Inside multi-letter matches such as `kh`, the displayed caret snaps to the start of the Bangla token. Modified editing/navigation keys pass through to the application.
* **Shortcut & Control Pass-through:** Standard layout operations (like `Ctrl + C`, `Ctrl + V`, `Ctrl + A`, `Space`, `Enter`) bypass phonetic interception automatically.

---

## Phonetic Layout Guide

Bornika follows the standard Avro phonetic transliteration guidelines:

### Vowels & Diacritics (Kar / Matra)
| Key | Independent | Dependent | Example |
|---|---|---|---|
| `o` | অ | | `kotha` $\rightarrow$ `কথা` |
| `O` | ও | ো | `kOtha` $\rightarrow$ `কোথা` |
| `a` | আ | া | `amar` $\rightarrow$ `আমার` |
| `i` | ই | ি | `iti` $\rightarrow$ `ইতি` |
| `I` / `ee` | ঈ | ী | `kee` $\rightarrow$ `কী` |
| `u` / `oo` | উ | ু | `kuku` $\rightarrow$ `কুকু` / `koo` $\rightarrow$ `কু` |
| `U` | ঊ | ূ | `dUro` $\rightarrow$ `দূর` |
| `e` | এ | ে | `keno` $\rightarrow$ `কেন` |
| `oi` / `OI` | ঐ | ৈ | `kOI` $\rightarrow$ `কৈ` |
| `ou` / `OU` | ঔ | ৌ | `kOU` $\rightarrow$ `কৌ` |
| `rri` | ঋ | ৃ | `krriShok` $\rightarrow$ `কৃষক` |

### Consonants & Signs
| Key | Bengali | Key | Bengali | Key | Bengali |
|---|---|---|---|---|---|
| `k` / `ko` | ক | `kh` | খ | `g` | গ |
| `gh` | ঘ | `c` | চ | `ch` | ছ |
| `j` | জ | `jh` | ঝ | `T` | ট |
| `Th` | ঠ | `D` | ড | `Dh` | ঢ |
| `N` | ণ | `t` | ত | `th` | থ |
| `d` | দ | `dh` | ধ | `n` | ন |
| `p` | প | `ph` / `f` | ফ | `b` | ব |
| `bh` / `v` | ভ | `m` | ম | `z` | য |
| `r` | র | `l` | ল | `S` / `sh` | শ |
| `Sh` | ষ | `s` | স | `h` | হ |
| `R` | ড় | `Rh` | ঢ় | `y` / `Y` | য় / য-ফলা |
| `Ng` / `NG` | ঙ / ঞ | `ng` | ং | `:` | ঃ |
| `^` | ঁ | `x` / `kx` | ক্স / ক্ষ | `J` | জ় |
| `t`` ` | ৎ | `$` | ৳ | `Z` | য-ফলা |

### Bare Unicode Forms

Press **Tab** to commit a bare form without adding a space.

* **Kar:** type **one backtick after the vowel**, as in Avro. For example, `i` types `ই`, `ki` types `কি`, and `` i` `` types only ই-কার (`U+09BF`). This works with `a`, `i`, `I`, `u`, `U`, `rri`, `e`, `OI`, `O`, `OU`, and their aliases. Lowercase `o` has no kar.
* **Fola:** type the fola key on its own, then **one backtick**: `` y` `` or `` z` `` for য-ফলা, `` r` `` for র-ফলা, `` b` `` or `` w` `` for ব-ফলা, `` m` `` for ম-ফলা, `` l` `` for ল-ফলা, `` n` `` for ন-ফলা, or `` N` `` for ণ-ফলা. Inside a word, the backtick still separates matches: `` am`ra `` types `আমরা`. To force a fola inside a word, put **two backticks before** its key instead. Uppercase `Z` always gives য-ফলা, even after a vowel: `oZambulens` types `অ্যাম্বুলেন্স`. For the reph sequence `র্`, type `r,,`.
* **Signs:** no prefix is needed for `^` (chandrabindu), `ng` (anusvara), `,,` (hasant), or `:` (bisorgo). Type `` :` `` for a literal colon.

Bornika commits the raw Unicode characters. The app and font may show a dotted circle, join the mark to preceding text, or display hasant and the consonant separately instead of a fola glyph. A single backtick after a consonant can still separate it from the next vowel: `` k`i `` types `কই`.

---

## Installation & Setup

### Requirements
* Fedora (or any Linux distribution running IBus).

### Quick Install (Pre-built Release)
To download and install the latest pre-built release of Bornika directly on your system, run:

```bash
curl -fsSL https://raw.githubusercontent.com/itsfuad/Bornika/main/install.sh | sh
```

This script automatically:
1. Downloads the pre-built `bornika-daemon` and its matching IBus component template from GitHub Releases.
2. Deploys the background binary to `~/.local/bin/bornika-daemon`.
3. Registers the Bornika engine template at `/usr/share/ibus/component/bornika.xml` (requires one-time `sudo` authentication to copy to the system directory).
4. Restarts the active IBus daemon session to load the engine.

### Build and Install from Source
If you prefer to compile and install Bornika from source, you will need the Rust toolchain (Cargo & Rustc) installed. Clone the repository and run:

```bash
./install-local.sh
```

---

## System Activation

Once installed, register Bornika as an active Input Source in your desktop environment:

1. Open your system's **Settings** (e.g. GNOME Settings).
2. Navigate to **Keyboard** $\rightarrow$ **Input Sources**.
3. Click the **`+` (Add)** button.
4. Select **Bengali** $\rightarrow$ **Bengali (Bornika)** and click **Add**.
5. Switch to the Bornika input source from your top-bar menu or press **`Super + Space`**.

### Legacy ANSI Output (Bijoy 2000)

For an existing legacy document, add **Bengali (Bornika ANSI)** as a separate input source and select **SutonnyMJ** in the target app. The font is not bundled. Keep using **Bengali (Bornika)** for normal Unicode text.

Both sources use the same phonetic keys, including bare kar and fola. Preedit is Unicode in both sources; only committed text is converted. For example, `ami` commits `Avwg` in ANSI mode, which SutonnyMJ displays as `আমি`. Literal colon (`` :` ``), bisorgo (`:`), and chandrabindu (`^`) stay distinct.

IBus sends UTF-8 text containing legacy glyph slots, not a raw Windows-1252 byte stream. An unsupported conjunct may display with a visible hasant instead of a single ligature. Use Unicode for new documents unless the destination requires Bijoy 2000 text.

---

> A tribute to <a href="https://github.com/itsfuad"><img src="https://images.weserv.nl/?url=github.com/mugli.png&w=60&h=60&fit=cover&mask=circle" width="30" alt="@mugli" /></a> Mehdi Hasan Khan - Creator of Avro Keyboard.

## License

Bornika is open-source software. Feel free to use, modify, and distribute it under the terms of the project's license.
