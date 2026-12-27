# Project rules

All reverse engineering must happen in a completely separate GPT-6.1 Sol chat, never in the main orchestration chat. This includes inspecting vendor internals, observing configuration traffic, interpreting captures and discovering commands. Implementation uses documented interfaces and sanitized findings only. Do not infer writes from a different model.

Keep vendor material, dumps, captures, personal profiles, paths and backups outside the repository. No firmware changes. Preserve existing settings and test on a backed-up spare slot only. Mark evidence levels clearly. Never publish raw device traffic.

Use Rust stable. Keep protocol logic portable and test it without hardware. Run format, tests, Clippy and a release build before publishing changes.
