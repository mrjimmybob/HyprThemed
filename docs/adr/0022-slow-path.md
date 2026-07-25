# 0022 - Slow Path

Decision

Trigger evaluation and cache rebuilding occur asynchronously.

Rationale

Keep expensive work off the workspace switching path.
