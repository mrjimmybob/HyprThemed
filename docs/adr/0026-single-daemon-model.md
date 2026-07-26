# 0026: Single Daemon Model

Decision:
HyprThemed supports exactly one daemon instance per user session.

Rationale:
Multiple daemons provide no practical benefit for the intended use case and would complicate IPC, configuration management, state management, and user experience.
