This is an early version for testing. Lumenark is an open-source RAW photo editor and photo library for Linux, macOS, and Windows.

**Keep a copy of your photos and your library.** Lumenark never changes your original files, but this version has not been tested much on real computers, especially on Windows and macOS.

## Which file do I need?

| System | File | First start |
|---|---|---|
| Windows | `lumenark-app-x86_64-pc-windows-msvc.zip` | If Windows warns: **More info → Run anyway** |
| macOS, Apple Silicon | `Lumenark-aarch64-apple-darwin.app.zip` | If macOS blocks it: **System Settings → Privacy & Security → Open Anyway** |
| macOS, Intel | `Lumenark-x86_64-apple-darwin.app.zip` | Same |
| Fedora | the file ending in `.x86_64.rpm` | Install it with `sudo dnf install ./<file>` |
| Ubuntu 22.04 or later | the file ending in `_amd64.deb`, or `_arm64.deb` for ARM | Install it with `sudo apt install ./<file>` |
| Other Linux | `lumenark-app-x86_64-unknown-linux-gnu.tar.xz` | Start `lumenark` in it |

Windows and macOS can warn because the downloads are not signed by a developer they know. Only continue if you downloaded the file from this page.

## Known gaps

- The Apple Silicon download is made on an Intel Mac and was not started before this release. The same version is built and checked on an Apple Silicon Mac after merging, but not started
- RAW photos were tested with only a few cameras
- HEIC photos need extra software on Linux and Windows. **Settings → Codecs** shows what is missing
- HDR was never tried on a real HDR screen
- Colors have not been checked on Windows, macOS, or screens with a wide color range
- Lumenark Hub was only tried on one computer, not over the internet
- All languages except English were translated by an AI and have not been read by somebody who speaks them well

All known gaps are in the [roadmap](https://github.com/Apertune-Dev/Lumenark/blob/main/docs/roadmap.md#known-gaps). To report a problem, choose **Report a problem…** in the menu of Lumenark. It collects your version, system, graphics card, and the log, and sends nothing by itself. If Lumenark does not start, use the [form](https://github.com/Apertune-Dev/Lumenark/issues/new?template=bug_report.md).
