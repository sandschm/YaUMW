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
| GOG games | yes | with a GOG account | runs the installer of the game |
| JetBrains Toolbox | yes | no | opens Toolbox |
| Ubisoft games | listed only | no | no |

Except for winget, you do **not** need any of these. YaUMW leaves out what is not there.

## Installation

Download `YaUMW-<version>-x64-Setup.exe` from the [releases page](https://github.com/sandschm/YaUMW/releases) and run it. It installs YaUMW for your user account only, so it needs no administrator rights. A newer version can be installed over an older one. Uninstalling leaves your settings and the history in `%APPDATA%\YaUMW`.

If you prefer not to install anything, [build the archive yourself](#building-it-yourself), unpack it and start `YaUMW.exe`. Keep the files together: without `Microsoft.Management.Deployment.winmd` YaUMW cannot talk to winget.

Neither the installer nor the programs are signed. Microsoft Defender SmartScreen may therefore warn about a downloaded copy (*More info → Run anyway*). **Smart App Control** blocks unsigned programs without a way around it. YaUMW does not start while it is on.

YaUMW needs a 64-bit Windows 11 with a current *App Installer* (winget). It has not been tested on Windows 10.

## Safety

- winget compares every installer with the checksum in its catalog.
- After each installation YaUMW asks Windows which version is there now. Only then does the list say *Installed and verified*. If an installer reports success without a new version, the list says *Not confirmed*.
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

You need [Rust](https://rustup.rs) and the C++ build tools of Visual Studio. The installer also needs [Inno Setup 6](https://jrsoftware.org/isinfo.php). Without it you only get the archive.

```powershell
cargo test --workspace   # tests
cargo run -p yaumw       # start the app
powershell -ExecutionPolicy Bypass -File packaging\package.ps1   # archive and installer in dist\
```

`crates/yaumw-windows` wraps the interfaces of Windows and is the only place with `unsafe` code. `crates/yaumw-core` contains the domain logic, `crates/yaumw` the window and the command line. A new update source is a new implementation of `AppSource` or `LauncherSource`. Texts are written in both languages right where they are used, with the `tr!` macro.

## Notes

- What YaUMW knows about Steam games is as recent as the last time Steam was running.
- The interfaces of GOG and Epic Games are unofficial and may change at any time. For Epic Games, YaUMW identifies itself with the publicly known ID of the Epic Games Launcher.
- YaUMW is not affiliated with Microsoft, Valve, Epic Games, GOG, Ubisoft or JetBrains.

## License

YaUMW is available under the [MIT license](LICENSE). The licenses of the libraries it uses ship with the app, see *Help → Licenses*.

Developed by Sandro Schmidt and Claude (Anthropic).
