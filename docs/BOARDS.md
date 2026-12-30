# Boards and DIY

[Back to the front page](../README.md).

> [!WARNING]
> **Use at Your Own Risk.** DeskBudai is a vibe-coded hobby project, built largely with AI. Real effort has gone into making it as secure as possible, but risks remain. It comes as it is, with no warranty. We accept no responsibility for any loss, damage or security problem that comes from using it. Use it at your own risk.

## Supported hardware

| Board | Screen | Sound | Status |
|---|---|---|---|
| [Waveshare ESP32-S3-Touch-AMOLED-2.16](https://www.waveshare.com/product/esp32-s3-touch-amoled-2.16.htm) | 480 × 480, touch | built in | **Supported.** This is the board DeskBudai is built and used on. |
| ESP32-S3-DevKitC-1 **N16R8**, with a microphone and amplifier you wire up | none | INMP441 and MAX98357A | **Experimental.** Not tried on a real board yet. |

No board? The [Windows Companion](SETUP.md#the-windows-companion) is the same bot in a window on your PC.

Speech to text, the wake word check and the AI all run on your PC or online, so a cheaper board doesn't give weaker answers.
Only ESP32-S3 boards are planned. Each bot needs a Windows PC on the same home network, and a USB-C **data** cable for the first flash.

## Parts for a home-made bot

This builds the screenless bot: it listens, answers, takes commands and sounds reminders, with no face or pages.
**Prove one set works before buying or soldering several.**

| Part | Choose | Price seen (December 2026) |
|---|---|---|
| Main board | ESP32-S3-DevKitC-1 **N16R8** (16 MB flash, 8 MB PSRAM). Not an N8 board with no R8 | £9.89 at [Mouser](https://www.mouser.co.uk), VAT not checked |
| Microphone | [INMP441](https://www.elecrow.com/inmp441-i2s-microphone-module.html) module | $5.00 |
| Amplifier | [MAX98357A](https://thepihut.com/products/max98357-i2s-amplifier-module) module | £5.30 |
| Speaker | 4 or 8 ohm, 2 to 3 W, for example [this enclosed one](https://thepihut.com/products/mono-enclosed-speaker-with-plain-wires-3w-4-ohm) | £3.90 |
| Wires and power | Jumper wires, soldering kit and a USB-C data cable. It runs from USB: the board has no battery charger | |

Shops often sell out, and prices change.

## Before you start

**Skill level: beginner, if you're happy to learn basic soldering.** No programming is needed. You'll solder a few pins,
join about a dozen wires by following the tables below, and let the app set up the board. The wiring has not been proved on a
real board yet, so expect to do some fault-finding.

| Tools | Notes |
|---|---|
| Soldering iron with a stand | A temperature-controlled one is easier to learn with |
| Solder, and brass wool or a damp sponge | Thin solder suits small pins |
| Side cutters | For trimming pins and wire ends |
| Small screwdriver | For amplifiers with screw terminals for the speaker |
| Multimeter (recommended) | To check the 5V pin and find bad joints |
| Breadboard (optional) | Holds everything steady while you test |

**Essentials:** the parts above, jumper wires to suit your pins (female to female if the board and modules all have pins),
a header strip if a module comes without one, a USB-C **data** cable, a Windows PC with DeskBudai on it, and 2.4 GHz Wi-Fi.

**Stay safe:** solder somewhere well ventilated, never leave the iron on unattended, wash your hands afterwards, and keep USB
unplugged while you solder or change wires.

## Wiring the DevKitC

It must be the N16R8 (16 MB of flash, 8 MB of PSRAM). Unplug it from USB before changing any wire.

![The whole wiring on one picture](images/diy-wiring.png)

[The same, step by step, with tick boxes](images/diy-steps.png)

### INMP441 microphone

| Microphone | DevKitC |
|---|---|
| VDD | **3V3** (never 5V: it would damage it) |
| GND | GND |
| L/R | GND |
| WS | GPIO 4 |
| SCK | GPIO 5 |
| SD | GPIO 6 |

### MAX98357A amplifier

| Amplifier | DevKitC |
|---|---|
| VIN | 5V |
| GND | GND |
| LRC | GPIO 4 (shared with the microphone's WS) |
| BCLK | GPIO 5 (shared with the microphone's SCK) |
| DIN | GPIO 7 |
| SD | GPIO 15 |
| GAIN | leave unconnected |

The speaker goes on the amplifier's + and − only. Neither side may touch ground.

### Before switching on

- The two pins called SD are different things: data on the microphone, on and off on the amplifier.
- On some copies of this board the 5V pin gives nothing until a small solder pad on the back is joined. If you have a multimeter, check there's about 5 V between 5V and GND.
- Keep the microphone's wires short, and away from the speaker's.
- Leave GPIO 8 to 14, 21 and 47 free: they're kept for a screen later.

## Setting it up

1. Plug it in at the socket marked **USB**, not the one marked UART or COM.
2. In the app: Bots, **Add a Bot**. Choose the DevKitC under Board, then Set It Up Over USB. If the bot says it's a different board, the app asks you which it is.
3. If it isn't found, hold BOOT, press and let go of RST, then let go of BOOT, and try again.

## Using it

**Hold BOOT to talk**, and let go when you've finished. Press it to stop an answer. The wake word is there too.

| Light | Meaning |
|---|---|
| Red, slowly breathing | No Wi-Fi |
| Amber, slowly breathing | Looking for the PC |
| Off | Ready |
| Blue | Listening |
| Purple | Thinking |
| Green | Speaking |
| White | Updating |

With no screen it can't show pages, notes or Now Playing, or ask you to Allow or Deny. What It Can Do, under Health, lists what works. The app can't tell whether the amplifier is there, so it asks you.

## Adding a vibration motor

**Experimental: nobody has tried this on a real board yet.** A small motor lets you feel an alert or a tap. Use at your own risk.

Buy a ready-made **vibration motor module** with three wires (signal, power and ground) and its own transistor, such as DFRobot's [DFR0440](https://wiki.dfrobot.com/DFR0440). Never connect a bare motor to a pin: it takes more current than a pin can give, and can damage the board.

| Module | ESP32-S3-DevKitC-1 | Waveshare AMOLED 2.16 |
|---|---|---|
| Signal | GPIO 16 | GPIO 44, only if you can find a pad marked RXD or 44 |
| Ground | GND | GND |
| Power | whatever the module's own page asks for (5V for the DFR0440) | the same |

1. Unplug the board from USB, and the battery if there is one.
2. Put a 4.7 kΩ resistor between signal and ground, so that it doesn't buzz as the bot starts.
3. Check that the module takes a 3.3 V signal. Never put more than 3.3 V on a pin.
4. Wire it up, check it against the table, and plug it in.
5. In the app: **Task Groups**, **Vibration Motor**, switch it on and press **Test It**.

The bot can't tell whether a motor is there, so it's off until you switch it on. On the Waveshare board, GPIO 44 is in Waveshare's pin list as the serial port's RXD. We haven't confirmed that there's a pad for it. If you can't find one, don't solder to anything else.

## Screens and other boards

**Not supported yet.** These come from the makers' pages and from reading the firmware, and are untried. Don't buy one
expecting it to work today.

| Board or part | Screen | What it would need |
|---|---|---|
| A 2.4-inch ILI9341 touch screen on the DevKitC | 240 × 320 | A screen driver and small pages. Planned after the screenless build works |
| [Waveshare AMOLED 1.75](https://www.waveshare.com/product/esp32-s3-touch-amoled-1.75.htm) | 466 × 466, round | The closest to today's board: pages fitted inside a circle |
| [Waveshare AMOLED 1.8](https://www.waveshare.com/product/esp32-s3-touch-amoled-1.8.htm) | 368 × 448 | Narrower pages and a different touch chip |
| [Waveshare LCD 4.3C](https://www.waveshare.com/product/esp32-s3-touch-lcd-4.3c.htm) | 800 × 480 | New drivers, with touch controls beside the bot |
| [M5Stack Atom VoiceS3R](https://docs.m5stack.com/en/core/Atom_VoiceS3R) | none | Its sound chip and a smaller storage layout |
| ESP32-S3-BOX-3, [M5Stack CoreS3](https://docs.m5stack.com/en/core/CoreS3) | 320 × 240 | New drivers and small pages |

## Batteries

The Waveshare AMOLED boards take a single 3.7 V lithium battery with a 2-pin **1.25 mm** plug (MX1.25, also called
PicoBlade). The common 2.0 mm JST-PH plug doesn't fit. Waveshare's own 1000 mAh battery, sold with the 2.16 board, fits its case.

- **Check which side is positive before plugging in.** Compare the red wire with the + mark on the board. The wrong way can destroy it.
- Choose one with a protection circuit. Never use one that's swollen, dented or punctured, and don't squeeze it into a case.

## Adding another board

1. Describe it in `deskbot-fw/src/boards/`: its name, parts, pins, and how to start its chips. Take pins from the maker's drawings, never from a guess.
2. Give it a feature in `deskbot-fw/Cargo.toml` and a line in `deskbot-fw/src/board.rs`.
3. A new kind of screen goes in `deskbot-fw/src/panels/`.
4. Add it to `BOARDS` in `src/boards.rs`, with the same name, and to `.github/workflows/release.yml`.

```
cd deskbot-fw
cargo build --release --locked                                              # the Waveshare
cargo build --release --locked --no-default-features --features devkitc-s3  # the DevKitC
```
