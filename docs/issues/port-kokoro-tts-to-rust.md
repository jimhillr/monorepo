---
kind: todo
priority: backlog
tags: [agent-generated]
epic: No Python
order: 10
added: 2026-11-29
---

docs/reviews/demo-recorder/tts/kokoro_tts.py is the only Python outside CI (QUAL-408, Jim 2026-11-29). Run Kokoro from Rust (ort with the kokoro ONNX model, or a Rust Kokoro crate), or drop narration for another Rust-only voice, then delete the script and its line in standards/python-files.toml. Update the tech radar row, which says Kokoro brings Python in.
