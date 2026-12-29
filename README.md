# fser (Frankly Simplish EPUB Reader)

fser is an intentionally minimal, local-only terminal UI EPUB reader focused on pure reading without unnecessary bloat.

## Why?
Because none of the existing EPUB readers met my standards. Some were too bloated or too stripped down and I didn't wanna lean on either. This project is some sort of balance between them.

## Installation.
Prerequisites:
- Rust/Cargo installed on your system (preferrably latest possible version)

### Latest release (recommended)
```bash
cargo install --locked fser
```

### Latest commit
```bash
cargo install --git https://codeberg.org/mezdoom/fser --locked
```

## Configuration.
There's no configuration screen inside fser, therefore you have to manually create and edit the config file yourself.

The configuration file is located at:
- `~/.config/fser/config.toml` on Linux,
- `~/Library/Application Support/fser/config.toml` on macOS,
- `%LOCALAPPDATA%\mezdoom\fser\config\config.toml` on Windows.

Bookmarks and the last reading position are stored in the platform-specific data directory:
- `~/.config/fser/bookmarks.toml` on Linux,
- `~/Library/Application Support/fser/bookmarks.toml` on macOS,
- `%LOCALAPPDATA%\mezdoom\fser\config\bookmarks.toml` on Windows.

### Config options:
- `bookmarks` (boolean, true by default): enable or disable functionality of bookmarks.
- `center_scroll` (boolean, true by default): whether to center the highlight line in the terminal. If disabled, will only scroll when the highlight line reaches the very top/bottom of the terminal.
- `reader_height` (u16, 100 by default): how many lines of content will be displayed in the reader.

## Usage.
```bash
fser (path to epub)
```

For a source checkout, build and run the same way:

```bash
cargo build --locked
cargo run --locked -- (path to epub)
```

The last reading position is restored automatically when bookmarks are enabled.

### Caveats.

- The terminal must be at least 76x25; smaller terminals show a size warning.
- No extra arguments yet.
- Malformed or unusual EPUBs may fail to open or render incompletely.
- Bookmarks and progress are enabled by default and stored locally. Disabling `bookmarks` in the config disables loading and saving both bookmarks and progress. This is to be decoupled soon.

## Binds.
- q -- Save progress & quit fser
- ?/F1 -- Bind help
- n/p -- Next/previous page/chapter
- j/k, Up/Down -- Scroll down/up
- d/u -- Scroll down/up but faster
- g/G -- Jump to top/bottom
- m -- View ebook metadata
- b -- Add/remove bookmark
- B -- Open bookmark menu

## Roadmap.
- [X] Separate ebook metadata page
- [X] Bookmarking support
- [ ] ???

## License.
GPL-3.0 only. Read more in [the license file](https://codeberg.org/mezdoom/fser/src/branch/main/LICENSE.md).
