# Clients: decisions

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Up: [Clients](../README.md). Holds: Architecture decision records, `NNNN-<what-was-decided>.md`, numbered once across every category. An accepted record changes by a new record that supersedes or amends it, by an amendment written into it under its own dated heading (as ADRs 0001, 0003, 0011 and 0020 were), or by a dated redaction of a private name; nothing else in it changes, and its front matter and the targets of its links are routing, and follow the files (ADR 0034 point 9, proposed, enforced pending the operator's word).

- [ADR 0036: The plugin carries the UI, and lightweight signals trigger it locally](0036-the-plugin-carries-the-ui-and-lightweight-signals-trigger-it-locally.md): accepted. The plugin carries ColdLight and every view on the person's machine; the hub, the AI, hooks and local code send typed signals that name what to show and carry its data, never the UI itself.
- [ADR 0044: Plugins for AI clients and plugins for Devagotchi are two kinds, and the hub gives its own address](0044-plugins-for-ai-clients-and-plugins-for-devagotchi-are-two-kinds-and-the-hub-gives-its-address.md): accepted. There are plugins for AI clients and plugins for Devagotchi itself; one client plugin serves both editions, and the hub tells it which it is and where to connect.

<!-- bebop:generated end -->
