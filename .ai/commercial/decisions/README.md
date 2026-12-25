# Commercial: decisions

<!-- bebop:generated begin: from .ai/taxonomy.toml and the documents' front matter; do not edit by hand -->

Up: [Commercial](../README.md). Holds: Architecture decision records, `NNNN-<what-was-decided>.md`, numbered once across every category. An accepted record changes by a new record that supersedes or amends it, by an amendment written into it under its own dated heading (as ADRs 0001, 0003, 0011 and 0020 were), or by a dated redaction of a private name; nothing else in it changes, and its front matter and the targets of its links are routing, and follow the files (ADR 0034 point 9, proposed, enforced pending the operator's word).

- [ADR 0003: hosted Devagotchi is pooled for free, one instance per paying customer](0003-hosting-pooled-free-per-instance-paid.md): accepted. Every hosted customer, free or paid, is a tenant in a pooled cell; a dedicated cell or instance is a paid option and a move keeps the address; managed and consulting customers on infrastructure they name keep their own instance; staff enter a space only by the customer's grant.
- [ADR 0007: Devagotchi core and enterprise, two repositories in the devagotchi organisation, Shippin as the host](0007-core-and-enterprise-boundary.md): accepted. One organisation (devagotchi) holds two repositories: the public core, and the private enterprise one where all multi-tenancy code lives and nowhere public; Shippin hosts it from outside.
- [ADR 0033: The control plane lives in the commercial binary as four domains, and Cloud Admin shows the fleet, each screen gated by role, flag and plan](0033-the-control-plane-lives-in-the-cloud-binary-and-cloud-admin-shows-the-fleet.md): accepted. The control plane lives in the commercial binary as four domains, and Cloud Admin shows the fleet, each screen gated by role, flag and plan.
- [ADR 0042: Every hub has its own address, and a tier changes limits and features, never the architecture](0042-every-hub-has-its-own-address-and-a-tier-changes-limits-and-features-never-the-architecture.md): accepted. Every customer's hub has an address of its own, random when free, chosen or their own domain when paid; a tier changes limits and features, never the architecture; and an email is never shown as a name.

<!-- bebop:generated end -->
