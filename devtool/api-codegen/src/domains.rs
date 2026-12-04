//! Each domain's wire types, by the domain's name in `devagotchi_hub::api::domains()`. A
//! domain gains a line here when it gains its typed API; its endpoints' `input` and
//! `output` must name types registered on that line.

/// The types `domain`'s endpoints take and answer with, and every type they reach.
pub fn types(domain: &str) -> Result<specta::Types, String> {
    match domain {
        "client_catalog" => {
            Ok(specta::Types::default().register::<devagotchi_connectors::ConnectorsAnswer>())
        }
        "identity" => {
            use devagotchi_hub::api::models::identity;
            Ok(specta::Types::default()
                .register::<identity::AuthorizeQuery>()
                .register::<identity::ConsentAnswer>()
                .register::<identity::MoveGuestPreview>()
                .register::<identity::MoveGuestConfirm>()
                .register::<identity::MoveGuestReceipt>()
                .register::<identity::ConnectedApps>()
                .register::<identity::AppScopesSet>()
                .register::<identity::AppEnd>()
                .register::<identity::AppChanged>())
        }
        "ops" => {
            use devagotchi_hub::api::models::ops;
            Ok(specta::Types::default()
                .register::<ops::TokensQuery>()
                .register::<ops::TokensAnswer>()
                .register::<ops::ToolListsAnswer>()
                .register::<ops::CallQuery>()
                .register::<ops::CallDetail>()
                .register::<ops::DevStats>()
                .register::<ops::DevStatsSet>()
                .register::<ops::DiagnosticsExport>()
                .register::<ops::DiagnosticsMade>())
        }
        "machines" => {
            use devagotchi_hub::api::models::machines;
            Ok(specta::Types::default()
                .register::<machines::MachineAdd>()
                .register::<machines::MachineAdded>()
                .register::<machines::MachineReadyQuery>()
                .register::<machines::MachineReady>())
        }
        "connections" => {
            use devagotchi_hub::api::models::connections;
            Ok(specta::Types::default()
                .register::<connections::ConnectionsAnswer>()
                .register::<connections::ConnectionAdd>()
                .register::<connections::ConnectionRemove>()
                .register::<connections::ConnectionsChanged>()
                .register::<connections::CallIn>()
                .register::<connections::CallAnswer>())
        }
        "knowledge" => {
            use devagotchi_hub::api::models::knowledge;
            Ok(specta::Types::default().register::<knowledge::KnowledgeAnswer>())
        }
        other => Err(format!(
            "the hub lists the domain `{other}`, but devtool/api-codegen/src/domains.rs has no \
             types for it: add a line registering its model's wire types"
        )),
    }
}
