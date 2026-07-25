# HyprThemed Functional Specification

Version: 1.0

---

# 1. Purpose

HyprThemed is a lightweight wallpaper manager for Hyprland.

It manages wallpaper sets rather than individual wallpapers and automatically
selects the appropriate wallpaper based on the active workspace, monitor,
wallpaper set and runtime variants.

The primary goals of the project are:

1. Learn idiomatic Rust.
2. Build a fast, lightweight wallpaper manager for daily use.

---

# 2. Scope

Version 1 supports:

- Hyprland only
- hyprpaper wallpaper backend
- Wallpaper sets
- Workspace-aware wallpapers
- Multi-monitor wallpapers
- Wallpaper variants
- Time-of-day triggers
- Weather triggers
- Wallpaper rotation
- Persistent state
- Command-line interface
- Background daemon

Version 1 does not support:

- Desktop environments other than Hyprland
- Multiple simultaneous active sets
- Plugins
- Animated wallpapers
- Multiple wallpaper backends

---

# 3. Runtime Model

HyprThemed runs as a daemon.

The daemon maintains runtime state and reacts to events.

Events include:

- Workspace changes
- Trigger changes
- Rotation events
- Configuration reloads
- User commands

The daemon is the only component permitted to modify runtime state.

---

# 4. Wallpaper Sets

Exactly one wallpaper set is active at any time.

Wallpaper sets are discovered automatically from the configured set directory.

The configuration specifies which sets are available.

Wallpaper files are never listed individually in the configuration.

---

# 5. Wallpaper Naming

Wallpaper files use the following naming convention:

w{workspace}[.m{monitor}][.variant...].{extension}

Examples:

w1.jpg

w2.night.jpg

w3.m1.jpg

w4.m2.rain.jpg

w5.m1.rain.night.jpg

Monitor and variant components are optional.

Workspace is mandatory.

The image extension is configured globally.

---

# 6. Variants

Variants modify wallpaper selection.

Examples include:

- morning
- day
- dusk
- night
- rain
- snow

Variants are supplied by trigger providers.

Variants may also be fixed or randomly selected.

Variant ordering in filenames is not significant.

The resolver shall match variants irrespective of filename order.

---

# 7. Trigger Providers

Trigger providers determine active runtime variants.

Version 1 defines:

Time of Day

Modes:

- provider
- random
- fixed variant

Weather

Modes:

- provider
- random
- fixed variant

Trigger providers operate independently.

Multiple active variants are supported.

Example:

rain + night

---

# 8. Wallpaper Resolution

Wallpaper selection depends on:

- active wallpaper set
- workspace
- monitor
- active variants

Resolution order:

1. Exact match
2. Partial variant match
3. Workspace wallpaper
4. Missing policy

The missing policy is configurable.

---

# 9. Rotation

Rotation determines the active wallpaper set.

Supported modes:

- fixed
- sequential
- random
- interval

Rotation state is persisted.

Configuration always overrides invalid persisted state.

---

# 10. Workspace Behaviour

Workspace switching is latency-critical.

Workspace changes shall use precomputed wallpaper assignments.

Workspace changes shall not:

- evaluate triggers
- scan the filesystem
- rebuild caches

Temporary use of stale wallpaper assignments is acceptable.

Responsiveness has priority over immediate consistency.

---

# 11. Monitor Behaviour

Physical monitor names are mapped to logical monitor identifiers.

Example:

m1 → DP-2

m2 → HDMI-A-1

Wallpaper files reference logical monitor identifiers.

---

# 12. Lockscreen

Wallpaper sets may include lockscreen images.

Lockscreen assets follow the same naming rules as workspace assets.

Example:

lock.jpg

lock.m1.jpg

lock.night.jpg

lock.m2.rain.jpg

The active lockscreen image shall be updated whenever the resolved asset changes.

---

# 13. Command Line Interface

HyprThemed exposes a command-line interface.

Version 1 commands include:

hyprthemed daemon

Starts the daemon.

hyprthemed list

Lists available wallpaper sets.

hyprthemed status

Displays daemon status.

hyprthemed set <name>

Activates a wallpaper set.

hyprthemed next

Activates the next wallpaper set.

hyprthemed previous

Activates the previous wallpaper set.

hyprthemed reload

Reloads configuration.

hyprthemed validate

Validates configuration and wallpaper assets.

hyprthemed doctor

Displays diagnostic information.

---

# 14. State

Persistent state stores runtime bookkeeping.

Examples:

- active set
- previous set
- last rotation

Runtime caches are not persisted.

---

# 15. Performance Requirements

Workspace switching shall appear instantaneous.

Filesystem scanning shall not occur during workspace changes.

Wallpaper assignments shall be precomputed.

Metadata may be cached.

Wallpaper images shall not be preloaded unless profiling demonstrates a measurable benefit.

---

# 16. Error Handling

Configuration errors shall be reported clearly.

Invalid wallpaper assets shall not terminate the daemon where recovery is possible.

Validation shall identify:

- missing wallpapers
- invalid filenames
- invalid monitor mappings
- duplicate assets

---

# 17. Non-Goals

Version 1 intentionally excludes:

- Plugin architecture
- Database storage
- Multiple desktop environments
- Wallpaper editing
- Wallpaper generation
- Theme generation
- AI integration

---

# 18. Future Work

Potential future features include:

- Seasonal triggers
- Geographic triggers
- Additional weather providers
- Additional wallpaper backends
- Live configuration editing
- External control API
- GUI configuration tool
