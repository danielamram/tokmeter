# Decisions

- **2026-12-03: Weighted tokens, not dollars.** Daniel is on a subscription, so dollars are not what he pays; the weights match the relative API prices of each token kind.
- **2026-12-03: Status line colours.** Green normally; yellow when context passes 200k (autocompact is at 300k); red with "new session?" when a session passes 10M weighted tokens. In the week to 2026-12-03 the 90th-percentile session was 3M and the ten sessions above about 7M were 58% of all spend.
- **2026-12-03: Assistant usage is deduplicated by message id** (falling back to request id), because one message's usage repeats on every content line.
