---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Big files in LFS (forge decision 0021)"
order: 35
added: 2026-12-23
---

Check the relay's Git LFS door ([secrets/service](../../secrets/service/README.md#relay), `/lfs`) live, once it has deployed. It was tested only with the Worker running locally: a 5 MB push and fetch, a bad hash and a wrong key. From an agent sandbox, push a `claude/*` branch that adds a 5 MB PDF with `chores creds push`, then in a fresh clone fetch it with `lfs.url` set to the relay's `/lfs` and compare the bytes. Do the same with a file just under 95 MB, which the sandbox's proxy or the Worker might refuse. Objects can't be deleted, so use files the repo needs (the ones in [lfs-move-existing-objects](lfs-move-existing-objects.md) or [lfs-psy-ents-books](../../psy_ents/issues/lfs-psy-ents-books.md)) rather than random bytes where possible. Done when both sizes come back unchanged and an unsigned request to `/lfs/objects/batch` answers 401.
