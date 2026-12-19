# Exit Game

A standalone native mod for the title that shows the pause menu's **Exit Game** item and
makes it end the title instead of reloading the last save. It is a DLL and works on the
title's own code in memory, so it does not depend on the runner that launched the game:
VODKA, LarpCity, [Kelvaroq](https://github.com/fablinoo/kelvaroq) and other runners all
work, as does any loader that puts the DLL in the game process.

This is the standalone form of the Exit Game feature from
[skuza-oss/vodka#2857](https://github.com/skuza-oss/vodka/pull/2857), so it can be used
without that PR being merged.

<img width="2560" height="1440" alt="image" src="https://github.com/user-attachments/assets/e24d1bd9-9d4b-48f9-8378-15c748c2e66f" />

<img width="2560" height="1440" alt="image" src="https://github.com/user-attachments/assets/82ef92f9-ca83-4b6d-b17d-7ab60a4419c5" />


## Install

1. Download `larp_exit_game.dll` from the
   [latest release](https://github.com/SavageCore/larp-exit-game/releases/latest).
2. Copy it into the `mods` folder next to the runner executable
   (`<runner>\mods\larp_exit_game.dll`, for example beside `vodka.exe`). Create `mods`
   if it does not exist.
3. Start the game through the runner as usual.

To remove it, delete the DLL from `mods`.

`LARP_EXIT_GAME=0` leaves both the item and the quit path to the title.

## Also from Geofferey

- [Skip Player Inputs](https://github.com/Geofferey/larp-skip-player-inputs): skips the
  ACCOUNT PICKER / PLAYER start screen and the "Controller Disconnected" message after it,
  through the title's own code, so the game goes straight to your most recent save.

## SavageCore's other mods

- [GTA+ Unlock](https://github.com/SavageCore/larp-gta-plus-unlock): makes the title's
  local GTA+ membership checks report an active membership.
- [Quicksave](https://github.com/SavageCore/larp-quicksave): F5 quick save and F6 quick
  load for the title without opening the pause menu.
- [RSG Account](https://github.com/SavageCore/larp-rsg-account): makes the Rockstar
  Account Linking Reward report as owned.

## Verify the download

Each release ships `larp_exit_game.dll.sha256` beside the DLL:

```powershell
$expected = (Get-Content .\larp_exit_game.dll.sha256).Split()[0]
(Get-FileHash .\larp_exit_game.dll -Algorithm SHA256).Hash.ToLower() -eq $expected
```

`True` means the file is intact. To compare by eye:

```powershell
Get-FileHash .\larp_exit_game.dll -Algorithm SHA256
```

In cmd.exe: `certutil -hashfile larp_exit_game.dll SHA256`

In Git Bash or WSL with `sha256sum`: `sha256sum -c larp_exit_game.dll.sha256`

The DLL is unsigned, so Windows SmartScreen may warn; the hash is the check.

## How it works

- On load, the mod registers for loader DLL notifications (`LdrRegisterDllNotification`).
- For each loaded module it checks the PE header's `SizeOfImage` and the bytes at the
  RVAs it hooks. The check is name-agnostic: any loader that maps the supported image as
  a module is recognized.
- On a match it makes two changes to the mapped image:
  - **Quit, not reload.** Slot 8 of the `StateDispatchScriptEvent` vtable is replaced
    with a function that ends the title for `joaat("exit_game")` and calls the title's
    function for every other event. Without it, the scripts load the last save again.
  - **Shown.** The call to `SetExitGameVisible` in the pause menu is redirected through
    a thunk that makes the visible flag 1. The item is shown only when the quit path is
    in place.
- **Ending.** It closes the title's window, which is what the close button does: a runner
  that handles the close suspends the title, drains saves and ends the process. If the
  close is not handled (the window procedure is still the title's), or the process is
  still running after 10 seconds, the process is ended directly.

Only the mapped image changes; the title's files are untouched.

Supported build: the original title executable with BLAKE3
`b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93` (the build PR #2857
targets, 1.0.2.1). Any other build is refused because the code bytes do not match.

## Build

```powershell
cargo build --release
```

The DLL is written to `target\release\larp_exit_game.dll`. The toolchain is pinned in
`rust-toolchain.toml`; the MSVC target and linker are required.

`cargo test` runs the hook tests against synthetic code and images.

## Releases

The workflow in `.github/workflows/release.yml` runs on tags:

```powershell
git tag v0.1.0
git push origin v0.1.0
```

It tests, builds, writes `larp_exit_game.dll.sha256`, and publishes a GitHub release with
the DLL and the checksum file.

## Scope and limits

- Local and in-memory only: it changes what the title's own code does in this process.
  Nothing is written to the game files.
- It works wherever a DLL can be loaded into the process that maps the supported image;
  a runner's `mods` folder is the usual install. The runner itself is not modified.
- Unsigned. Use at your own risk. Not affiliated with Rockstar Games or skuza.

## Credits

The Exit Game implementation is by [Geofferey](https://github.com/Geofferey), as
contributed in [skuza-oss/vodka#2857](https://github.com/skuza-oss/vodka/pull/2857),
ported from ReVIctory, which ported the quit path from gamingwithhomie/larp#613.
This repository packages it as a standalone DLL with a CI-built release.

## License

GPL-3.0-or-later, as the ported code is. See [LICENSE](LICENSE).
