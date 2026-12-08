# WR2 Linear Wheel Steering

A small, free mod for **World Racing 2 - Champion Edition** for people who play with a steering wheel.

**Without the mod**, the faster you drive, the further you have to turn your wheel to get the same reaction. This happens even with all driving assists turned off.

**With the mod**, the same wheel movement turns the car's front wheels by the same amount at any speed. The hidden steering curve and automatic countersteering are removed too.

Gamepad and keyboard steering stay as they were. Force feedback is not modified. None of the game's files are changed.

> **GOG version:** works.
> **Steam version:** not tested yet. It may or may not work. Trying it is safe: if the mod does not recognise your game, it changes nothing.

## Install

**1. Download the mod.** Open the [latest release](https://github.com/Excidion/wr2-linear-wheel-steering/releases/latest) and click the file named `wr2-linear-wheel-steering-….zip`. Do **not** pick "Source code".

**2. Unzip it.** Right-click the downloaded file and choose **Extract All**.

**3. Open your game folder.**

- **GOG Galaxy:** select the game, click the settings icon next to the Play button, then **Manage installation → Show folder**.
- **Steam:** right-click the game in your library, then **Manage → Browse local files**.
- **Without a launcher:** open the folder you installed the game into.

**4. Open the folder called `x64`** inside the game folder. You should see a file called `WR2_PC` there.

**5. Copy these two files into `x64`:**

- `dinput8.dll`
- `wr2wheel.ini` (Windows may show it as just `wr2wheel`)

If Windows asks whether to replace an existing `dinput8.dll`, choose **no**. You already have another mod there, and the two cannot be used together.

**6. Start the game** as usual and drive.

## Set up your wheel

1. In your wheel's own software, set the rotation to **540 degrees**. This is a good starting point.
2. In the game's control settings, set up your wheel's steering and pedals if you have not already.

If you prefer another rotation, see [Settings](#settings).

## Check that it works

Drive for a few seconds, then open the file `wr2wheel.log` in the `x64` folder (double-click it, or open it with Notepad).

| You see | What it means | What to do |
|---|---|---|
| `wheel steering is in use` | The mod is working | Nothing. Enjoy. |
| `steering hook installed`, but not the line above | The mod loaded, but the game does not treat your device as a wheel | Follow [Tell the game it is a wheel](#tell-the-game-it-is-a-wheel) |
| `NOT active, game left unchanged` | The mod does not recognise your version of the game | [Report it](https://github.com/Excidion/wr2-linear-wheel-steering/issues) |
| There is no `wr2wheel.log` | The game did not load the mod | Check that both files are in `x64`, not in the main game folder. The mod only works with the 64-bit game from that folder. |

### Tell the game it is a wheel

1. Close the game.
2. In the main game folder (not `x64`), open `CtrlMappings.ini` with Notepad.
3. Find the block whose `MyName=` line shows your wheel's name. There may be more than one; change each of them.
4. In that block, change the `UseMode=` line to `UseMode=2`.
5. Save, then start the game.

## Settings

Open `wr2wheel.ini` in the `x64` folder with Notepad. You can keep the game running: changes apply about a second after you save.

| Setting | Normally | What it does |
|---|---|---|
| `Enabled` | `1` | Set to `0` to get the game's original steering back, for comparison |
| `WheelRotation` | `540` | Enter the rotation your wheel is set to, in degrees |
| `LockRotation` | `540` | How far you turn, side to side in total, to get from full left to full right. A smaller number means quicker steering. |

Example: your wheel is set to 900 degrees but you want it to steer like a 540 degree wheel. Enter `WheelRotation=900` and `LockRotation=540`.

`LockRotation` should not be larger than `WheelRotation`, or you cannot reach full steering.

## Good to know

- Some cars may sway when you accelerate out of a corner. The game's hidden countersteering used to dampen this, but it also made the steering feel numb at speed.
- Your antivirus may warn about `dinput8.dll` because it is not digitally signed. All of its source code is on this page.
- Made and tested with a Fanatec CSL DD. It is not tied to any wheel brand.

## Uninstall

Delete `dinput8.dll`, `wr2wheel.ini` and `wr2wheel.log` from the `x64` folder.

---

Unofficial fan mod, not affiliated with the game's developer or publisher. Free to use and change under the [MIT license](LICENSE). Developers: see [DEVELOPMENT.md](https://github.com/Excidion/wr2-linear-wheel-steering/blob/main/DEVELOPMENT.md).
