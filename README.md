# HyprThemed

> A lightweight, event-driven wallpaper manager for Hyprland, written in Rust.
---
HyprThemed is intentionally opinionated. It targets Hyprland only, prefers convention over configuration, and optimises for simplicity, responsiveness and maintainability rather than supporting every possible desktop environment or wallpaper workflow.
---

## Overview

HyprThemed manages wallpaper **sets** rather than individual wallpaper images.

Instead of manually changing wallpapers or maintaining multiple Hyprland configurations, HyprThemed automatically selects the correct wallpaper for each workspace based on configurable rules such as:

* active wallpaper set
* workspace
* monitor
* time of day
* weather
* future trigger providers

The goal is to make desktop theming dynamic while remaining lightweight, predictable and easy to configure.

---

## Why HyprThemed?

Most wallpaper managers only rotate individual images.

HyprThemed treats wallpapers as complete themed collections.

For example:

```
Poodles
 ├── Workspace 1
 ├── Workspace 2
 ├── Workspace 3
 └── ...

Fish
 ├── Workspace 1
 ├── Workspace 2
 ├── Workspace 3
 └── ...

Sci-Fi
 ├── Workspace 1
 ├── Workspace 2
 ├── Workspace 3
 └── ...
```

Each set can optionally contain variants.

For example:

```
Workspace 1
    day
    night
    rain
    snow
```

The appropriate image is selected automatically.

---

## Features

### Current Goals

* Hyprland support
* hyprpaper backend
* Workspace-aware wallpapers
* Wallpaper sets
* Monitor-specific wallpapers
* Variant support
* Time-of-day variants
* Weather variants
* Rotation policies
* Persistent state
* Lightweight daemon
* Minimal dependencies

---

## Design Goals

HyprThemed is designed around a few simple principles:

* Keep the implementation simple.
* React to events rather than polling.
* Prioritise workspace switching performance.
* Discover wallpapers automatically from the filesystem.
* Keep configuration small and readable.
* Build a tool suitable for everyday use.

---

## Command Line Interface

HyprThemed provides a command-line interface for interacting with the running daemon.

Examples:

hyprthemed daemon

hyprthemed status

hyprthemed list

hyprthemed set "Sci Fi"

hyprthemed next

hyprthemed previous

hyprthemed reload

hyprthemed validate

hyprthemed doctor

---

## Wallpaper Layout

Wallpaper assets are organised by set.

Example:

```
sets/

├── poodles/
│   ├── w1.jpg
│   ├── w2.jpg
│   ├── w3.jpg
│   ├── w1.night.jpg
│   ├── w1.rain.jpg
│   ├── w1.rain.night.jpg
│   ├── lock.jpg
│   └── ...
│
├── fish/
│   ├── ...
│
└── scifi/
    └── ...
```

Workspace images follow the naming convention:

```
w{workspace}[.m{monitor}][.variant...].{extension}
```

Examples:

```
w1.jpg
w3.night.jpg
w2.m1.jpg
w4.m2.rain.jpg
w8.m1.rain.night.jpg
```

---

## Configuration

HyprThemed uses a TOML configuration file.

Typical configuration controls:

* active wallpaper sets
* rotation policy
* trigger providers
* monitor mappings
* image format
* backend selection

Wallpaper files themselves are **never** listed in the configuration.

---

## Architecture

At a high level:

```
             Hyprland
                 │
                 ▼
          Event Dispatcher
                 │
                 ▼
           State Engine
                 │
         ┌───────┴────────┐
         ▼                ▼
   Asset Resolver    Rotation Engine
         │                │
         └───────┬────────┘
                 ▼
        Wallpaper Backend
                 │
                 ▼
             hyprpaper
```

---

## Project Status

HyprThemed is currently under active development.

The architecture and specification have been completed.

Implementation has just begun.

The project is not yet ready for production use.

---

## Documentation

Project documentation can be found in:

```
README.md
SPEC.md
PRINCIPLES.md
ROADMAP.md

docs/
└── adr/
```

---

## Contributing

At the moment this is a personal project and daily-use tool.

Suggestions, bug reports and discussions are always welcome.

---

## Licence

This project is released under the MIT License.
