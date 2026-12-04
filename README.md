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

### From source
```bash
cargo install --git https://codeberg.org/maero/fser --locked
```

## Usage.
```bash
fser (path to epub)
```

More arguments may or may not come in future updates.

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

## Notes.
- fser currently assumes consistent terminal width. If you bookmark a line and then reopen fser in a thinner terminal, the bookmarks may drift. This will be resolved once I figure it out. You can help, too. [ ] ???

## License.
GPL-3.0 only. Read more in [the license file](https://codeberg.org/maero/fser/src/branch/main/LICENSE.md).
