# Deployment: decisions

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Up: [Deployment](../README.md). Holds: Architecture decision records, `NNNN-<what-was-decided>.md`, numbered once across every category; never edited once accepted, only superseded.

- [ADR 0010: devagotchi.com follows `main` while the release channels are built, and the operator chooses its channel from Cloud Admin](0010-devagotchi-com-follows-main-while-channels-are-built.md): accepted. devagotchi.com follows `main` until the operator moves it, and its update channel is chosen on a screen.
- [ADR 0011: Paths are the boundaries, names are aliases: the hub loads on its IP and on any name](0011-paths-are-the-boundaries-names-are-aliases.md): accepted. Every part answers under its path on every name and on the IP; names are aliases.
- [ADR 0028: Regions, servers and cells are data the operator enters, and every server joins as a machine](0028-regions-servers-and-cells-are-data-and-every-server-joins-as-a-machine.md): accepted. Regions, servers and cells are data the operator enters in Cloud Admin, and every server joins the fleet as a machine.
- [ADR 0029: Placement: the region is chosen, the cell is assigned, nothing runs until it is used, and a move keeps the address](0029-placement-the-region-is-chosen-the-cell-is-assigned-and-a-move-keeps-the-address.md): accepted. A customer chooses the region, the service assigns the cell, nothing runs until it is used, and a move keeps the address.
- [ADR 0030: One edge routes every address to the cell that holds it, and a move changes no address](0030-one-edge-routes-every-address-to-the-cell-that-holds-it.md): accepted. One edge routes every address to the cell that holds it, so a move changes no address.
- [ADR 0031: Provisioning is a resumable job of idempotent steps, run through the cell's own hub and the server's own broker, never by hand](0031-provisioning-is-a-resumable-job-of-idempotent-steps-run-through-the-cells-own-hub.md): accepted. Provisioning is a resumable job of idempotent steps, run through the cell's own hub and the server's own broker, never by hand.
- [ADR 0032: A client's own hub is made by the same job and the same runbook, tagged, listed with its health, version and claim, and updated from Cloud Admin](0032-a-clients-hub-is-made-by-the-same-job-and-runbook-tagged-and-updated-from-cloud-admin.md): accepted. A client's own hub is made by the same job and runbook, tagged, listed with its health, version and claim, and updated from Cloud Admin.
- [ADR 0033: The control plane lives in the commercial binary as four domains, and Cloud Admin shows the fleet, each screen gated by role, flag and plan](0033-the-control-plane-lives-in-the-cloud-binary-and-cloud-admin-shows-the-fleet.md): accepted. The control plane lives in the commercial binary as four domains, and Cloud Admin shows the fleet, each screen gated by role, flag and plan.

<!-- bebop:generated end -->
