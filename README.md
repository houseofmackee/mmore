# mmore

[![CI](https://github.com/houseofmackee/mmore/actions/workflows/ci.yml/badge.svg)](https://github.com/houseofmackee/mmore/actions/workflows/ci.yml)

`mmore` is a terminal pager in the spirit of `more`. It pages plain text like
`more` does, renders Markdown files as formatted text, and syntax-highlights source
code.

```sh
mmore README.md          # rendered Markdown
mmore src/main.rs        # highlighted code
git log | mmore          # paging piped input
mmore -n a.txt b.txt     # several files, with line numbers
mmore https://github.com/houseofmackee/mmore   # a repository's README
mmore /bin/ls            # binary files as a hex dump, as xxd shows them
```

## Install

With [Homebrew](https://brew.sh), on macOS or Linux:

```sh
brew install houseofmackee/tap/mmore
```

To install and upgrade it by its short name (`brew install mmore`), add and trust
the tap once; Homebrew asks for trust before it installs a tap's formula by its
short name:

```sh
brew tap houseofmackee/tap
brew trust houseofmackee/tap
```

The plan for getting into homebrew-core, so that no tap is needed, is in
[packaging/homebrew-core](packaging/homebrew-core/README.md).

Or download the archive for your platform from the
[latest release](https://github.com/houseofmackee/mmore/releases/latest), check it
against `SHA256SUMS.txt`, and put `mmore` somewhere on your `PATH`. There are
builds for macOS (Apple silicon and Intel) and Linux (x86_64 and ARM); the Linux
ones are statically linked and run on any distribution.

To build it yourself, you need a Rust toolchain (`cargo`). From a checkout of this
repository:

```sh
cargo install --path .
```

This builds an optimized binary and puts it in `~/.cargo/bin`. To install it
somewhere else, add `--root DIR` (the binary goes in `DIR/bin`).

The Homebrew formula also installs shell completions and a manual page
(`man mmore`). Without Homebrew, `mmore` writes them itself:

```sh
mmore --completions zsh > ~/.zfunc/_mmore    # also bash, fish, elvish, powershell
mmore --man > ~/.local/share/man/man1/mmore.1
```

## Features

- **Pager**: `more`-style keys plus a few from `less`, search, several files, a
  help screen (press `h`), and a status line with your position.
- **Markdown**: headings, emphasis, lists, task lists, block quotes, GitHub alerts,
  code blocks with highlighting, tables that fit the terminal width, footnotes,
  images, front matter, and clickable links.
- **Syntax highlighting** for the languages listed by `mmore --list-languages`,
  including Rust, Python, JavaScript, TypeScript, Go, C, C++, Java, Ruby, shell,
  SQL, HTML, CSS, JSON, YAML, and TOML. Large files open at once; colors fill in
  from the top while you read.
- **Fits the terminal**: everything re-flows when the window is resized, and
  output that fits on one screen is printed without starting the pager.
- **Colors in the input**: output from `git log --color`, `ls --color`, compilers,
  and `man` keeps its colors, bold, and underline, like `less -R`.
- **Plays well with pipes**: piped input is shown while it is still arriving
  (`F` follows new input, like `less`), and when the output is not a terminal,
  `mmore` prints plain text, like `cat`.

## Keys

| Key | Action |
|-----|--------|
| `Space`, `f`, `PgDn` | Next page (at the end of a file: next file) |
| `b`, `PgUp` | Previous page |
| `Enter`, `j`, `Down` | Next line |
| `k`, `Up` | Previous line |
| `d` / `u` | Half a page down / up |
| `g`, `Home` / `G`, `End` | Top / bottom |
| `120g`, `50%` | Go to line 120, or halfway (type the number first; `5j` moves 5 lines) |
| `w` | Wrap long lines, or cut them off at the screen edge |
| `Left` / `Right` | Scroll sideways when long lines are cut off |
| Mouse wheel | Scroll 3 lines (with `--mouse`) |
| Click a link | Follow it (with `--mouse`) |
| `F` | Follow new input at the end, as with `tail -F`, for piped input and files (any key stops) |
| `/pattern`, `?pattern` | Search forward / backward |
| `&pattern` | Show only lines that match (`&` and Enter shows all again) |
| `]` / `[` | Next / previous heading (Markdown) |
| `t` | Table of contents (Markdown): choose with `j`/`k`, Enter goes there |
| `n` / `N` | Next / previous match |
| `Esc` | Clear search highlighting |
| `:n` / `:p` | Next / previous file |
| `=`, `:f`, `Ctrl-G` | Show the file name and line number |
| `r` | Switch between the rendered view and the raw source |
| `x` | Switch a binary file between the hex dump and text |
| `m` + letter, `'` + letter | Mark the current place / go back to that mark |
| `''` | Go back to where you were before the last jump |
| `Tab` / `Shift-Tab` | Select the next / previous link (Markdown) |
| `Enter` | Follow the selected link (see [Following links](#following-links)) |
| `Backspace` | Go back to where the last followed link was |
| `v` | Edit the file in `$VISUAL` or `$EDITOR`, at the current line, then reload it |
| `R` | Reload the file |
| `s` | Save the lines shown to a new file |
| `\|` | Send the lines shown to a command, such as `wc -l` or `pbcopy` |
| `h` | Help |
| `Ctrl-Z` | Suspend (`fg` resumes) |
| `q`, `:q`, `Ctrl-C` | Quit |

Searches and filters are regular expressions. They ignore case unless the pattern
contains an uppercase letter. While you type a search, the view already jumps to
the first match; Enter keeps it and Esc goes back to where you were. An empty
search pattern repeats the previous search. As in `less`, a `!` at the start
(`/!pattern`, `&!pattern`) looks for lines that do not match, and while typing a
search, Ctrl-K highlights the matches without moving (the prompt shows
`Keep-pos`) and Ctrl-R treats the pattern as plain text instead of a regular
expression (`Regex-off`). With several files, a search that
finds nothing more in the current file goes on to the next file with a match (or
the previous one, going backward).
`s` and `|` work on the lines as shown: after a filter, rendered (or the source,
after `r`), and without colors. So `&error` followed by `|wc -l` counts the error
lines, and `s` keeps piped input that is gone otherwise. `s` does not overwrite a
file that exists; `|` runs the command with the terminal, so its output shows
until you press Enter.

Searches, filters, `|` commands, and marks are remembered between sessions, as in
`less`: Up and Down in a search, filter, or `|` prompt go through earlier ones,
and `'` and a letter goes to a mark set in an earlier session (opening its file,
if needed). They are kept in `~/.local/state/mmore/history` (or
`$XDG_STATE_HOME/mmore/history`), readable only by you; set `MMORE_HISTORY` to
another file, or to an empty value to remember nothing.

A filter also applies to piped input as it arrives, so `tail -f app.log | mmore`
followed by `&error` shows new errors only.

## Options

| Option | Effect |
|--------|--------|
| `-n`, `--line-numbers` | Show source line numbers (in rendered Markdown, the line where each block starts) |
| `-S`, `--chop-long-lines` | Cut long lines off at the screen edge instead of wrapping them |
| `-x N`, `--tabs N` | Put tab stops every N columns (default 8) |
| `-s`, `--squeeze-blank` | Show runs of blank lines as one blank line |
| `--header N` | Keep the first N lines on top while scrolling (CSV headings, `ps` output) |
| `+LINE`, `+G`, `+/PATTERN`, `+?PATTERN` | Start at a line, the end, the first match, or the last match (in the first file) |
| `--pattern PATTERN` | Same as `+/PATTERN` |
| `-p`, `--plain` | Show files as plain text, without rendering or highlighting |
| `-l`, `--language LANG` | Treat the input as `LANG`, by name or extension (`rust`, `py`, `md`) |
| `--theme NAME` | Highlighting theme; `--list-themes` shows the choices |
| `--color WHEN` | `auto`, `always`, or `never` |
| `--hyperlinks WHEN` | Clickable links: `auto`, `always`, or `never` |
| `--width N`, `--max-width N` | Render width, and the cap for Markdown (default 100) |
| `--ascii` | Draw Markdown structure with ASCII characters only |
| `--no-front-matter` | Hide YAML or TOML front matter |
| `-e`, `--exit-at-eof` | Quit when paging past the end, like classic `more` |
| `--watch` | Reload the file whenever it changes on disk |
| `--no-pager`, `--always-page` | Never page, or page even short input |
| `-X`, `--keep-screen` | Leave the last screen in the terminal after quitting |
| `--mouse` | Scroll with the mouse wheel and click links (see below) |
| `--show-escapes` | Show escape codes in plain text (`^[[31m`) instead of their colors |
| `--force` | Open binary files as text instead of as a hex dump (`x` switches) |

Run `mmore --help` for the full list.

### Defaults with `MMORE_OPTS`

Options in the `MMORE_OPTS` environment variable apply to every run. Options given
on the command line take precedence:

```sh
export MMORE_OPTS='-n --theme "Solarized (dark)"'
mmore notes.md                    # line numbers, Solarized
mmore --theme InspiredGitHub x.rs # line numbers, InspiredGitHub
```

### Config file

Defaults and key bindings can also go in a config file:
`~/.config/mmore/config` (or `$XDG_CONFIG_HOME/mmore/config`), or the file named
in `MMORE_CONFIG`. Set `MMORE_CONFIG` to an empty value to ignore the file. Each
line is either options, written as on the command line, or `bind KEY ACTION`;
lines starting with `#` are comments:

```sh
# Line numbers and a light theme by default.
-n
--theme InspiredGitHub

# x quits, Ctrl-J pages down, and q does nothing.
bind x quit
bind Ctrl-J page-down
bind q nothing
```

Options in the file come first, then `MMORE_OPTS`, then the command line, so each
can override the one before. Bindings replace the default meaning of a key; the
help screen (`h`) lists them at the end. A mistake in the file stops `mmore` with
the line number, before anything is shown.

Keys are a character (`x`, `G`, `/`), or one of `Enter`, `Tab`, `Shift-Tab`,
`Backspace`, `Esc`, `Space`, `Up`, `Down`, `Left`, `Right`, `Home`, `End`,
`PageUp`, `PageDown`, `Insert`, `Delete`, and `F1` to `F12`, with `Ctrl-` or
`Alt-` in front as needed. The actions are `line-down`, `line-up`, `page-down`, `page-up`, `half-page-down`, `half-page-up`, `top`, `bottom`, `percent`, `search-forward`, `search-backward`, `next-match`, `previous-match`, `clear-search`, `filter`, `command`, `show-position`, `toggle-raw`, `toggle-wrap`, `scroll-left`, `scroll-right`, `follow`, `next-heading`, `previous-heading`, `contents`, `next-link`, `previous-link`, `back`, `set-mark`, `go-to-mark`, `edit`, `reload`, `help`, `suspend`, `quit`, and `nothing`. Typing in a
prompt (after `/`, `:`, `&`, `m`, or `'`) is not affected.

### Mouse

With `--mouse`, the wheel scrolls three lines at a time, and clicking a link
follows it (see [Following links](#following-links)). The terminal then sends
mouse clicks to `mmore` instead of selecting text, so it is off by default. To
select text while it is on, drag while holding Shift in most terminals (Option in
iTerm2). To turn it on for good, add it to `MMORE_OPTS`.

Some terminals scroll pagers with the wheel even without `--mouse`, by turning
wheel turns into arrow keys. In those, text selection keeps working as usual.

## Colors and themes

`mmore` uses 24-bit color when the terminal advertises it (`COLORTERM=truecolor`),
otherwise 256 or 16 colors. Markdown uses the terminal's own palette, so it matches
your color scheme.

Without `--theme`, code is highlighted with `base16-ocean.dark`, or `InspiredGitHub`
on a light background. To tell which it is, `mmore` checks `COLORFGBG`, then asks
the terminal for its background color. If neither works, or over SSH, it assumes a
dark background; set `--theme` (for example in `MMORE_OPTS`) to choose. To pick
your own theme for each kind of background instead, set `--theme-light` and
`--theme-dark` (in the config file, say); `--theme` still wins over both.

Set `NO_COLOR` to turn colors off. Bold, underline, and reverse video are kept, so
headings and search matches stay visible.

## Clickable links

Links in Markdown become clickable (OSC 8 hyperlinks) in terminals known to
support them, including iTerm2, WezTerm, Warp, kitty, Ghostty, foot, Konsole,
Windows Terminal, and VS Code. Only absolute URLs (such as `https://` and `mailto:`)
are clickable this way; relative paths can be followed in the pager instead (see
below). Use `--hyperlinks always` or `never` to override the detection.

## Following links

While paging Markdown, `Tab` selects the next link on the screen (shown in reverse
video, with its target in the status line) and `Shift-Tab` the previous one;
`Enter` follows the selected link:

- A link to a heading in the same file (`#usage`) jumps to that heading, using the
  anchors GitHub gives headings.
- A link to another local file (`docs/guide.md`, or `docs/guide.md#install`) opens
  that file in `mmore`, relative to the directory of the current file. It is added
  to the files being paged, so `:n` and `:p` reach it too.
- A web or mail link (`https://`, `mailto:`) is opened with `open` on macOS or
  `xdg-open` elsewhere. Other kinds of URLs are not opened.

`Backspace` goes back to where you were when you followed the link, one link at a
time. Any other key leaves the selection, so `Enter` scrolls as usual again.
With `--mouse`, clicking a link follows it right away.

Links can also be followed in the raw source view (`r`), where the whole link as
written (`[text](url)`) is the link; `]`, `[`, and `t` find the headings there
too.

## Piped input

Input from a pipe is shown as it arrives, so `make 2>&1 | mmore` starts paging
right away and `tail -f app.log | mmore` keeps growing (`mmore app.log` and `F` work
too, see below); press `F` to keep the newest
lines in view. The same goes for pipes given as file names, such as named pipes
(FIFOs) and process substitution: `mmore <(make 2>&1)`. While input is still arriving, the status line shows
`(waiting for input)` at the end instead of a percentage. Piped input is shown as
plain text, unless its first line names a language (`#!/usr/bin/env python3`),
in which case `mmore` waits for the end and highlights it. Line numbers (`-n`)
for piped input always leave room for five digits, since its length is unknown.

`F` also follows a file: `mmore app.log` and `F` show lines as they are added,
like `tail -F`. The file is read again by name each time it changes, so this
goes on when the log is rotated (moved away and started anew, or truncated);
very large files take a moment to read again each time.

### As git's pager

`mmore` can page git's output, with git's colors:

```sh
git config --global core.pager mmore
```

Output that fits on the screen is printed without paging (as git's default,
`less -FRX`, does), and quitting early is fine for git. To use `mmore` for one
command only, set `GIT_PAGER=mmore`.

## Documents on the web

A web address (`http://` or `https://`) is fetched and shown like a file, using
the `curl` command:

```sh
mmore https://example.com/docs/guide.md
mmore https://github.com/houseofmackee/mmore              # its README
mmore https://github.com/houseofmackee/mmore/blob/main/CHANGELOG.md
```

What the document is comes from the end of its address (`guide.md` is rendered as
Markdown). For GitHub, GitLab (gitlab.com), and Codeberg, a repository's address
shows its README, a folder's address (`/tree/` on GitHub and GitLab, `/src/` on
Codeberg) the README of that folder, and a file's address (`/blob/`, `/-/blob/`,
or `/src/`) the file itself rather than the web page around it. Relative links in a fetched document lead to the
documents next to it, so `Tab` and `Enter` (see
[Following links](#following-links)) work through a repository's documentation;
`R` fetches the document again. A fetched page cannot open `file://` links on your
machine.

Fetching gives up after 30 seconds, and documents over 100 MB are refused. A
name that exists as a file is always read as that file.

## Compressed files

Files compressed with gzip, bzip2, xz, or zstd are recognized by their first
bytes and shown decompressed, using the `gzip`, `bzip2`, `xz`, or `zstd` command
(which must be installed). What is inside is judged by the name without the
compression extension, so `guide.md.gz` is rendered as Markdown and `main.rs.xz`
is highlighted as Rust. `R` and `--watch` decompress them again; they cannot be
opened in the editor (`v`).

## When output is not a terminal

If the output goes to a pipe or a file, `mmore` prints plain text: no rendering,
no colors, and no pager. Markdown and code are printed as written; color codes in
plain text are removed, so `mmore build.log | grep error` matches the text you
see. Tabs become spaces and other control characters are shown as `^X`. Piped
input is copied through as it arrives, so `tail -f app.log | mmore | grep error`
works. Add `--color always` to get rendered, colored output anyway.

## Colors in the input

Plain text keeps the colors and attributes it was written with: color codes from
tools such as `git`, `ls`, `grep --color`, and compilers, and the backspace
overstriking that `man` uses for bold and underline. The codes are turned into
`mmore`'s own styles rather than passed to the terminal, so search, wrapping, and
widths work on the visible text, and nothing in the input can move the cursor or
change terminal settings. Other control sequences (such as erase line in progress
output) are removed; unknown ones are shown as `^[`. Markdown and code files are
not affected: their own rendering and highlighting apply. `--show-escapes` shows
the codes as text instead, which helps when debugging colored output.

## Development

```sh
cargo test      # unit, snapshot, and command-line tests
cargo clippy --all-targets -- -D warnings
```

`tests/pty/terminal_checks.py` runs the built binary in a pseudo-terminal to check
what unit tests cannot reach: paging keys, search, resizing, colors, hyperlinks,
the mouse, streaming piped input, suspending with Ctrl-Z (using a small
job-control shell), and the terminal background query. Run it after a build:

```sh
cargo build && python3 tests/pty/terminal_checks.py
```

GitHub Actions runs formatting, clippy, the tests, and the terminal checks on Linux
and macOS for every push to `main` and every pull request
(`.github/workflows/ci.yml`).

### Releasing

Move the `Unreleased` notes in `CHANGELOG.md` into a section for the new version,
set the version in `Cargo.toml`, commit, and push a matching tag:

```sh
git tag v0.2.0 && git push origin v0.2.0
```

`.github/workflows/release.yml` checks that the changelog has a section for the
version (it becomes the release notes), runs the full CI on the tagged commit, and only
if it passes builds the four binaries, publishes them with checksums as a GitHub
release, and updates the formula in
[houseofmackee/homebrew-tap](https://github.com/houseofmackee/homebrew-tap). The
tap update needs the `TAP_DEPLOY_KEY` secret (a write deploy key of the tap).

Markdown rendering has snapshot tests (using `insta`) over the documents in
`tests/fixtures/markdown`. After an intended change to the output, review and
update them with `cargo insta review` (from the `cargo-insta` tool), or run the tests
with `INSTA_UPDATE=always`
and check the diff.

`PLAN.md` describes the design and the milestones it was built in.

## Credits

`mmore` is built on [syntect](https://github.com/trishume/syntect),
[pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark),
[crossterm](https://github.com/crossterm-rs/crossterm), and
[clap](https://github.com/clap-rs/clap). The bundled TypeScript and TOML grammars
come from other projects; see `assets/syntaxes/SOURCES.md` for their sources and
licenses.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

The bundled grammars in `assets/syntaxes` keep their own licenses (Apache-2.0 and
MIT); see `assets/syntaxes/SOURCES.md`.
