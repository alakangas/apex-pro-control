# Project rules

The main chat can observe facts, inspect normal application behaviour and verify documented device operations. Delegate reverse engineering with Ghidra or similar analysis tooling exclusively to a completely separate GPT-6.1 Sol chat. Bring back only sanitized findings. Do not infer writes from a different model.

Keep vendor material, dumps, captures, personal profiles, paths and backups outside the repository. No firmware changes. Preserve existing settings and test on a backed-up spare slot only. Mark evidence levels clearly. Never publish raw device traffic.

Use Rust stable. Keep protocol logic portable and test it without hardware. Run format, tests, Clippy and a release build before publishing changes.
