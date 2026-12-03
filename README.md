<h1 align="center">Valhalla Supermassive - Multi-Mode Reverb and Delay Plugin for Windows 10/11</h1>

<p align="center"><i>Valhalla Supermassive is a reverb and delay plugin built for long, atmospheric tails and dense ambient textures. It is made by Valhalla DSP and is popular with electronic producers, film and game composers, and anyone who wants a space that sounds larger than the room they are sitting in.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-23a5d5?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Valhalla Supermassive on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://team-bird-branch.github.io/valhalla-supermassive/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Valhalla Supermassive

Valhalla Supermassive is an audio effects plugin in VST3 and VST2 format for Windows hosts. Valhalla DSP built it as a free plugin focused on huge reverbs and delays, and what sets it apart from most stock reverbs is its collection of distinct modes, each with its own character rather than a single algorithm with different presets.

The plugin runs inside a digital audio workstation such as Ableton Live, FL Studio, Cubase, Reaper, or Studio One. It processes audio through twelve reverb and delay modes, each with controls for delay time, feedback, modulation, density, and wet/dry mix. It sits on an insert or send track next to your other plugins, and its settings are saved with your project file so a mix recalls exactly as you left it.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB or more |
| GPU or network | No GPU requirement; internet only for download | Any display adapter |
| Storage | 100 MB free | 500 MB free |
| Host software | VST3 or VST2 compatible 64-bit DAW | Recent 64-bit DAW with VST3 support |

## What It Does

* Generates reverb tails that stretch from short room ambience to minutes-long washes depending on mode and decay settings.
* Produces echo patterns with independent delay time and feedback so repeats can build, thin out, or smear into the reverb.
* Modulates the tail with slow pitch drift to keep long reverbs from sounding static or metallic.
* Switches between twelve modes that range from tight plates to sprawling clouds and feedback delays.
* Blends dry and wet signal with a mix control that works on inserts and on send tracks alike.
* Saves every parameter with the DAW project so sessions reload with the same space and delay settings.

## Why It's Useful

Most DAWs ship with a reverb that is fine for a snare or a vocal, but falls apart when you want a sound to hang in the air for several seconds without turning into noise. Valhalla Supermassive handles that case directly: the long modes hold together instead of building up harsh resonance, so a pad or a guitar note can decay for ten seconds and still sound clean.

Delay and reverb usually live in two separate plugins, which means two windows, two sets of parameters, and two places to look when a sound is not sitting right. Here both are in one window with one mix control, so dialing in a ping-pong echo that dissolves into a hall is a matter of adjusting a few knobs rather than chaining devices.

Because it is free, it is also a low-risk way to find out whether a particular reverb character suits a track. You can put it on a send, try several modes, and keep the project if it works, without committing budget to a plugin you have not heard in context.

## Getting Started

1. Download the Windows installer from the Valhalla DSP site and run it, accepting the default VST3 install path so your DAW can find it.
2. Open your DAW and rescan plugins, then add Valhalla Supermassive to an insert slot on a track or to a return track.
3. Pick a mode from the mode selector to set the overall character, starting with a long reverb mode for pads or a delay mode for rhythmic material.
4. Set the Mix control to around 30 to 50 percent for an insert, or leave it at 100 percent if the plugin is on a send.
5. Adjust Decay and Feedback to taste, then play your source audio and confirm the tail length and echo pattern sound right before moving on.

## Common Tasks

**Add a long tail to a pad.** Insert Valhalla Supermassive on the pad track, choose a large reverb mode, raise Decay until the tail lasts several seconds, and set Mix near 40 percent. Shorten Decay if the tail starts to mask the next chord.

**Create a tempo-synced echo.** Switch to one of the delay modes, enable tempo sync if your host passes tempo, and set the delay time to a note value such as a dotted eighth. Raise Feedback until the repeats are audible but still fade out.

**Send several tracks into one reverb.** Create a return track with Valhalla Supermassive set to 100 percent wet, then raise the send level on each source track. This keeps every instrument in the same space and uses less CPU than one instance per track.

**Tame a reverb that sounds harsh.** Lower the Density control and reduce Modulation slightly, then shorten Decay. Long tails with high density and heavy modulation are the usual cause of a metallic or ringing quality.

## FAQ

### Can Valhalla Supermassive run as a standalone application?
No, it is a plugin only and needs a VST3 or VST2 compatible host to load it. Open your DAW and add it to a track or return channel rather than launching it on its own.

### Does it work in 32-bit DAWs?
The current Windows build is 64-bit, so a 32-bit host will not load it. Most modern DAWs are 64-bit, and you can check under your host's About or Help menu.

### How much CPU does one instance use?
A single instance is light, but long decay settings and multiple instances on many tracks add up. Putting one instance on a return track and sending several sources to it is the usual way to keep usage down.

### Can I use the same preset across different DAWs?
Yes, the plugin stores presets in its own format and the same preset file works in any host that loads the plugin. Save presets from the plugin's own preset menu rather than relying on the DAW preset browser.

## Notes

Valhalla Supermassive and Valhalla DSP are trademarks of Valhalla DSP, LLC. Windows is a trademark of Microsoft Corporation. This page is an informational write-up and is not affiliated with or endorsed by either company.