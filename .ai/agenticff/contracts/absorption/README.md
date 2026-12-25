# AgenticFF: contracts: absorption

How the Go AgentHub was absorbed into this repository (2026-11-14 to 12-04): each packet's
source comparison and handoff, the manifests of the source files read (`s1` to `s5`), and the
preserved-source inventory. The manifests are as recorded, except one path in `s1-files.json`
whose file was named after a machine: it reads `deploy/bundles/hosts/[a machine, name redacted].env`
since 2026-12-23, its blob hash kept.

`deploy/scripts/check-absorption.py` reads the manifests. The comparisons and handoffs beside them
are dated research, [`research/`](../../research/README.md), named `<date>-absorption-<packet>.md`.
