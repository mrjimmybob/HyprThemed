# HyprThemed Design Principles

## Purpose

This document defines the engineering principles that guide the design and implementation of HyprThemed.

When making design decisions, these principles take precedence over personal preference or unnecessary complexity.

---

# Principle 1 - Learn Idiomatic Rust

The primary goal of HyprThemed is to become proficient in writing idiomatic Rust.

Designs should favour:

* clear ownership
* explicit state
* simple lifetimes
* idiomatic Rust patterns
* readable code

Avoid forcing Rust to behave like C++, Java or C#.

When in doubt, prefer the solution that teaches better Rust.

---

# Principle 2 - Solve the Problem

HyprThemed exists to solve one problem:

> Manage wallpaper sets efficiently on Hyprland.

Features that do not improve this goal should be postponed or rejected.

---

# Principle 3 - Simplicity First

Prefer the simplest design that correctly solves the current problem.

Do not introduce abstraction until multiple implementations actually exist.

Avoid premature optimisation.

Avoid clever solutions.

Simple code is easier to understand, debug and maintain.

---

# Principle 4 - Filesystem Is the Database

Wallpaper assets live in the filesystem.

Configuration defines behaviour.

The filesystem defines content.

Image metadata should not be duplicated inside configuration files.

---

# Principle 5 - Configuration Defines Policy

Configuration answers questions such as:

* Which sets are active?
* How are they rotated?
* Which triggers are enabled?
* Which monitors exist?

Configuration does **not** list individual wallpaper files.

---

# Principle 6 - One Source of Truth

Every piece of information has exactly one owner.

Examples:

* Hyprland owns the current workspace.
* Rotation owns the active set.
* Trigger providers own active variants.
* Asset Scanner owns the asset index.
* Configuration owns policy.
* State owns persisted runtime information.

Information should never be duplicated.

---

# Principle 7 - Separate Fast and Slow Paths

Workspace switching is latency-critical.

Workspace changes must be handled using precomputed data.

Background work such as:

* trigger evaluation
* asset scanning
* cache rebuilding
* configuration reload

must never block workspace switching.

Responsiveness is more important than immediate consistency.

---

# Principle 8 - Event-Driven Architecture

HyprThemed reacts to events.

It does not continuously poll the system.

Examples:

* workspace changes
* timer events
* weather updates
* configuration reloads

Events update internal state.

State changes drive wallpaper updates.

---

# Principle 9 - Cache Metadata, Not Images

Cache information that is expensive to compute.

Examples:

* parsed configuration
* asset index
* resolved workspace assignments
* provider state

Do not preload or cache wallpaper images unless profiling proves it is beneficial.

---

# Principle 10 - Keep Dependencies Small

Every dependency increases complexity.

A dependency should only be introduced when it clearly improves:

* correctness
* maintainability
* learning value
* development speed

Avoid unnecessary libraries.

---

# Principle 11 - Test Pure Logic

Unit tests should focus on deterministic behaviour.

Examples include:

* asset resolution
* filename parsing
* rotation logic
* trigger evaluation
* fallback behaviour

Do not over-engineer tests for IPC or external integrations.

---

# Principle 12 - Build Incrementally

Develop HyprThemed in complete, working milestones.

Each milestone should produce a working feature.

Avoid leaving multiple partially implemented subsystems.

---

# Principle 13 - Document the Why

Code explains **how**.

Documentation explains **why**.

Important design decisions should record the reasoning behind them so future changes can be evaluated against the original intent.

---

# Principle 14 - Optimise Only After Measuring

Do not optimise based on assumptions.

Implement the simplest correct solution first.

Profile before introducing additional complexity.

---

# Principle 15 - Finish the Project

A finished project is more valuable than a perfect design that never ships.

When faced with multiple acceptable solutions, prefer the one that is:

* easier to understand
* easier to implement
* easier to maintain
* more likely to reach completion

---

# Decision Checklist

Before introducing a new feature or changing the architecture, ask:

1. Does this help me learn idiomatic Rust?
2. Does this make HyprThemed a better wallpaper manager?
3. Does it solve a real problem that exists today?
4. Does it make the code simpler rather than more complicated?
5. Can it be implemented without violating the principles above?

If the answer to most of these questions is "no", the change should probably not be made.

