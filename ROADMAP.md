# HyprThemed Roadmap

This roadmap defines the implementation milestones for HyprThemed.

Each milestone should satisfy the following rules:

* The project must compile.
* The repository must remain in a working state.
* Every milestone must produce a usable improvement.
* Large unfinished branches should be avoided.
* Features are implemented from the inside out.

---

# Project Status

* [x] Project created
* [x] Git repository created
* [x] Initial specification written
* [x] Design principles defined
* [x] Architecture decisions recorded

---

# Milestone 1 — Project Foundation

## Goal

Create the project skeleton and establish the basic application structure.

## Deliverables

* Cargo project created
* Repository structure defined
* Basic logging
* Application starts successfully
* Version information displayed
* Configuration file location resolved
* Basic error handling

## Exit Criteria

Running:

```
cargo run
```

starts the application successfully.

---

# Milestone 2 — Configuration System

## Goal

Load, validate and expose configuration.

## Deliverables

* TOML configuration loading
* Configuration validation
* Default configuration paths
* Helpful configuration errors
* Configuration model complete

## Exit Criteria

Configuration is fully loaded and validated.

---

# Milestone 3 — State System

## Goal

Persist runtime state.

## Deliverables

* Load state file
* Save state file
* Create default state
* Handle missing state gracefully

## Exit Criteria

State survives application restart.

---

# Milestone 4 — Asset Scanner

## Goal

Discover wallpaper assets automatically.

## Deliverables

* Scan configured set directory
* Validate filenames
* Validate workspaces
* Validate monitor mappings
* Validate variants
* Build in-memory asset index

## Exit Criteria

Application can discover all available assets without configuration.

---

# Milestone 5 — Asset Resolver

## Goal

Resolve the correct wallpaper.

## Deliverables

* Workspace resolution
* Monitor resolution
* Variant resolution
* Fallback resolution
* Missing asset policy

## Exit Criteria

Given a workspace and runtime state, the resolver always returns the expected asset.

---

# Milestone 6 — Rotation Engine

## Goal

Select the active wallpaper set.

## Deliverables

* Fixed mode
* Sequential rotation
* Random rotation
* Interval support
* State persistence

## Exit Criteria

Rotation behaves according to configuration.

---

# Milestone 7 — Trigger Framework

## Goal

Produce runtime variants.

## Deliverables

* Trigger abstraction
* Fixed trigger mode
* Random trigger mode
* Provider trigger mode

## Exit Criteria

Triggers correctly produce active variants.

---

# Milestone 8 — Time of Day Provider

## Goal

Support automatic time-of-day variants.

## Deliverables

* Provider implementation
* Morning
* Day
* Dusk
* Night

## Exit Criteria

Changing time updates active variants.

---

# Milestone 9 — Command Line Interface

Goal

Provide a stable public interface for interacting with HyprThemed.

Deliverables

• command parsing
• list
• status
• set
• reload
• validate
• doctor

Exit Criteria

Users can inspect and control HyprThemed without editing configuration files.

---

# Milestone 10 — Workspace Cache

## Goal

Precompute wallpaper assignments.

## Deliverables

* Cache current assignments
* Fast workspace lookup
* Background cache rebuilding
* Cache invalidation

## Exit Criteria

Workspace changes require no asset resolution.

---

# Milestone 11 — Hyprland IPC

## Goal

Receive events from Hyprland.

## Deliverables

* Connect to IPC socket
* Parse workspace events
* Handle reconnects
* Event dispatching

## Exit Criteria

Workspace changes are detected without polling.

---

# Milestone 12 — Hyprpaper Backend

## Goal

Apply wallpapers.

## Deliverables

* Wallpaper application
* Multi-monitor support
* Error handling
* Backend abstraction (if required)

## Exit Criteria

Workspace changes update wallpapers correctly.

---

# Milestone 13 — Daemon Integration

## Goal

Integrate all components.

## Deliverables

* Event loop
* State updates
* Background processing
* Graceful shutdown

## Exit Criteria

HyprThemed operates continuously as a daemon.

---

# Milestone 14 — Lockscreen Support

## Goal

Manage lockscreen wallpapers.

## Deliverables

* Lock asset resolution
* Symlink mode
* Copy mode
* Automatic updates

## Exit Criteria

Lockscreen wallpaper always matches the active set and variants.

---

# Milestone 15 — Weather Provider

## Goal

Support weather-driven variants.

## Deliverables

* Weather provider abstraction
* Provider implementation
* Variant mapping
* Refresh scheduling

## Exit Criteria

Weather changes update wallpapers automatically.

---

# Milestone 16 — Optimisation

## Goal

Improve performance where necessary.

## Deliverables

* Profiling
* Performance improvements
* Memory improvements
* Startup improvements

## Exit Criteria

No optimisation is performed without profiling evidence.

---

# Milestone 17 — Documentation

## Goal

Complete project documentation.

## Deliverables

* User guide
* Configuration reference
* Asset naming reference
* Installation guide
* Developer guide

## Exit Criteria

A new user can install and configure HyprThemed without reading the source code.

---

# Milestone 18 — Version 1.0

## Goal

Release HyprThemed.

## Deliverables

* Feature complete
* Stable
* Documented
* Tagged release
* GitHub release

## Exit Criteria

HyprThemed is suitable for daily personal use.

---

# Future Ideas (Post v1)

These features are intentionally outside the scope of Version 1.

* Geographical triggers
* Seasonal triggers
* Holiday triggers
* Additional weather variants
* Additional time-of-day variants
* Multiple wallpaper backends
* IPC control interface
* Live configuration reload
* Plugin system
* Wallpaper transitions
* Animated wallpaper support
* Wallpaper statistics
* Theme integration
* Per-workspace rotation policies

---

# Definition of Done

A milestone is complete when:

* The implementation compiles without warnings.
* The feature works as designed.
* Existing functionality still works.
* Tests (where appropriate) pass.
* Documentation has been updated.
* Changes have been committed to Git.

No milestone is considered complete if the repository is left in a partially working state.
