# Runtime

JohnWick.exe owns the Macroquad window, audio mixer and controller polling. UI state gates updates. Only Playing advances a Bevy App with the Combat plugin at 60 simulation ticks per second. Player action resolution precedes guard decisions. A single Arena resource owns bounded actor lists and transient effects. Replacing that resource drops the previous sector. The Book resource loads once.

The operating system reads the app icon from the executable. The same ICO supplies window icon pixels. In-game navigation uses separately drawn arrows.

Auto-aim selects the nearest living opponent with clear sight after player movement. Pressing Enter near an unlocked door advances the run. The companion retraces player movement and resets at sector start.

Physics uses a 32 by 16 occupancy grid, separate-axis sliding, sampled rays and four-neighbor breadth-first distances. Character masks are embedded at build time. RON content is external. Audio is synthesized once. No asset server or network service runs.

Store writes a versioned RON envelope through a sibling temporary file, syncs and decodes it, rotates validated records and renames the new file. A legacy bare record can be read. Slot snapshots contain sector-start state. Profile and settings are separate. Unknown future schemas require explicit migration.
