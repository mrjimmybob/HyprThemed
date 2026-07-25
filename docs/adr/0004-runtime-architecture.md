# 0004 - Runtime Architecture

Decision

HyprThemed is implemented as a daemon.

Rationale

Workspace changes, timers and future triggers are naturally event-driven.

A daemon avoids shell scripts and external orchestration.
