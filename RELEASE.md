# OpenPrompter — latest build

The `latest` release is a rolling build of `master` — the native teleprompter
binary for every supported platform, attached to the
[latest release](https://github.com/hieudoanm/open.prompter/releases/tag/latest):

| Platform            | Asset                                       |
| ------------------- | ------------------------------------------- |
| macOS Apple Silicon | `open-prompter-aarch64-apple-darwin`        |
| macOS Intel         | `open-prompter-x86_64-apple-darwin`         |
| Linux x86_64        | `open-prompter-x86_64-unknown-linux-gnu`    |
| Windows x86_64      | `open-prompter-x86_64-pc-windows-msvc.exe`  |
| Windows ARM64       | `open-prompter-aarch64-pc-windows-msvc.exe` |

Each asset carries a `<asset>.sha256` checksum file. Verify after downloading:

```bash
shasum -a 256 -c open-prompter-<triple>.sha256
```
