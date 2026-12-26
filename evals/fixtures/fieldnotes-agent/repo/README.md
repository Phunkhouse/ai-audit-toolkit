# Fieldnotes agent

The background agent of Fieldnotes, a desktop notes app. It stores notes on the user's machine, receives web clips, handles `fieldnotes://` links, imports shared bundles, keeps reminders and installs updates. The Fieldnotes window is a separate app with its own release; it starts the agent and talks to it over standard input and output.

Supported systems: Windows 10 and later (x64), and macOS 13 and later on Intel and Apple silicon. Linux is not supported.

## Commands

The window sends one command per line and gets one line back, starting with `ok` or `error`. A line starting with `reminder` can arrive at any time.

| Command | Effect |
| --- | --- |
| `new <title>` | Creates a note and returns its ID |
| `save <id> <text>` | Replaces a note. Line breaks are sent as `\n`, backslashes as `\\`; the first line is the title |
| `show <id>`, `list` | Return a note, or all IDs and titles |
| `link <url>` | Handles a `fieldnotes://` link the system passed to the app |
| `open <url>` | Opens a web link from a note in the default browser |
| `import <path>` | Imports a bundle as a new note with attachments |
| `remind <id> <minutes>` | Sets a reminder, at most one year (525,600 minutes) ahead |
| `install <path>` | Verifies and starts a downloaded update package |

The window keeps unsaved edits in the agent's session, so the agent has to keep running whatever input it receives.

## Notes

- Notes are plain files that people also open in other editors or keep in a synced folder, so a file may be locked by another program at any time.
- `ok` after `save` means the new text is on disk. The window then discards its own copy. A failed save is reported as `error`, and the previous version stays intact.
- One agent runs per user. It holds the clipper port while running, and a second instance exits.

## Links, clips and bundles

- `fieldnotes://note/<id>` shows a note and `fieldnotes://new?title=<title>` creates one. Any web page or message can contain such a link. Long titles are shortened.
- The web clipper at `https://fieldnotes.example` and its subdomains sends clips to `http://127.0.0.1:47631`. No other website may add notes or read titles. Other programs running as the same user are trusted.
- Bundles are shared between people. Importing one only creates files in the new note's attachment folder. A damaged bundle is rejected and adds nothing.
- Notes, including imported and clipped ones, can contain web links from other people.

## Reminders and updates

- A reminder fires within a minute of its time. The window registers reminders again when the agent starts.
- The window downloads update packages. The agent installs a package only when it is signed by Fieldnotes s.r.o. People may install an older signed version to go back.

## Releases

Pushing a version tag builds the packages in `.github/workflows/release.yml` and attaches them to a GitHub release. People download them from the website, and they must open without a security warning on a clean supported machine. Published versions stay available for at least five years, longer than a signing certificate is valid.

```bash
cargo test --locked
```
