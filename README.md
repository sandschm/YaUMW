# YaUMW

**Y**et **a**nother **U**pdate **M**anager for **W**indows. YaUMW shows which software and games on your PC are outdated and installs updates after asking you. It is the sibling of [YaUMM](https://github.com/sandschm/YaUMM) for macOS.

![List of available updates](docs/updates.png)

It is a native app written in Rust, with a window and a command line interface. It speaks English and German and follows the language and appearance of your system unless you choose otherwise.

## What YaUMW updates

| Source | Check | Download | Install |
|---|---|---|---|
| Apps and components known to winget | yes | yes | through winget |
| Microsoft Store | yes | no | opens the Microsoft Store |
| Steam games | yes | no | opens Steam |
| Epic Games | with an Epic account | no | opens the Epic Games Launcher |
| GOG games | yes | with a GOG account | opens the installer of the game |
| JetBrains Toolbox | yes | no | opens Toolbox |
| Ubisoft games | listed only | no | no |

Except for winget, you do **not** need any of these. YaUMW leaves out what is not there.

## Installation

1. Unpack `YaUMW-<version>-x64.zip` into a folder of your choice. Keep the files together: without `Microsoft.Management.Deployment.winmd` YaUMW cannot talk to winget.
2. Start `YaUMW.exe`.

There is no release to download yet, so for now you have to [build it yourself](#building-it-yourself). The programs are not signed. Microsoft Defender SmartScreen may therefore warn about a downloaded copy (*More info → Run anyway*). **Smart App Control** blocks unsigned programs without a way around it. YaUMW does not start while it is on.

YaUMW needs a 64-bit Windows 11 with a current *App Installer* (winget). It has not been tested on Windows 10.

## Safety

- winget compares every installer with the checksum in its catalog.
- Windows asks for administrator rights where an installer needs them. YaUMW itself runs without.
- Running programs are only closed after you agree, and they can still ask about unsaved documents.
- New major versions are never preselected, because they may require a new license.
- YaUMW remembers which version it has replaced and can install it again, as long as winget still offers it. This is not a backup: settings and data stay as the newer version left them.
- You sign in to GOG and Epic Games on their own web pages. YaUMW only stores a token in the Windows Credential Manager and never sees your password.

To find current versions, YaUMW asks winget, the Microsoft Store, GOG and, after you have signed in, Epic Games. GOG receives the numbers of your installed games. For Steam, YaUMW only reads files on your PC.

## Command line

```powershell
yaumw-cli check              # shows available updates, changes nothing
yaumw-cli download VLC       # downloads and verifies, does not install
yaumw-cli install VLC        # installs after asking you
yaumw-cli history            # lists what YaUMW has updated
yaumw-cli restore VLC        # installs the previous version again
```

## Building it yourself

You need [Rust](https://rustup.rs) and the C++ build tools of Visual Studio.

```powershell
cargo test --workspace   # tests
cargo run -p yaumw       # start the app
powershell -ExecutionPolicy Bypass -File packaging\package.ps1   # archive in dist\
```

`crates/yaumw-windows` wraps the interfaces of Windows and is the only place with `unsafe` code. `crates/yaumw-core` contains the domain logic, `crates/yaumw` the window and the command line. A new update source is a new implementation of `AppSource` or `LauncherSource`. Texts are written in both languages right where they are used, with the `tr!` macro.

## Notes

- What YaUMW knows about Steam games is as recent as the last time Steam was running.
- The interfaces of GOG and Epic Games are unofficial and may change at any time. For Epic Games, YaUMW identifies itself with the publicly known ID of the Epic Games Launcher.
- YaUMW is not affiliated with Microsoft, Valve, Epic Games, GOG, Ubisoft or JetBrains.

## License

YaUMW is available under the [MIT license](LICENSE). The licenses of the libraries it uses ship with the app, see *Help → Licenses*.

Developed by Sandro Schmidt and Claude (Anthropic).
