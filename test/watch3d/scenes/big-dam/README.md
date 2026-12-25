# big-dam — dam break, 128 wide

Engine asks: the dam scene scaled to 128x128 (64 m world, 64 tiles, 48
awake). The stress case: memory pages, working sets, step cost at scale.

Watch for: 0.033 ms/step with 48 tiles awake — the engine barely notices
the 4x world. Status: runnable (`--video big-dam`).
